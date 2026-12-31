<script setup lang="ts">
import { computed, markRaw, nextTick, ref, shallowRef, onMounted, onBeforeUnmount } from 'vue'
import {
  DialogRoot,
  DialogPortal,
  DialogOverlay,
  DialogContent,
  DialogTitle,
  DialogDescription,
  DialogClose,
} from 'reka-ui'
import {
  ArrowDownToLine,
  FolderOpen,
  FolderUp,
  Folder,
  FileText,
  Search,
  X,
  CornerDownLeft,
} from '@lucide/vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import { browseDirectory, cancelBrowse } from './browse'
import { tr, message, countLabel } from './i18n'
import { type Entry, type Host, endpoint, join, format } from './workspace'
import { fileText } from './exchange'

const props = defineProps<{
  host: Host
  cwd?: string
  path: string
  options: string[]
  locate: boolean
  deep?: boolean
  locked: boolean
}>()
const emit = defineEmits<{ pick: [dir: string, entry: Entry, locate: boolean]; close: [] }>()
type Found = { dir: string; entry: Entry }
type Report = {
  visited: number
  matches: number
  skipped: number
  unreadable: number
  limited: boolean
  cancelled: boolean
}
const path = ref(''),
  dir = ref(''),
  filter = ref(''),
  error = ref(''),
  loading = ref(false),
  entries = ref<Found[]>([])
const pattern = ref(''),
  min = ref<number>(),
  max = ref<number>(),
  report = ref<Report>(),
  selected = shallowRef<Found>()
const list = ref<HTMLElement>()
const page = ref(0),
  size = 50
const filtered = computed(() => {
  const query = filter.value.trim().toLowerCase()
  return query ? entries.value.filter((v) => v.entry.name.toLowerCase().includes(query)) : entries.value
})
const results = computed(() => filtered.value.slice(page.value * size, (page.value + 1) * size))
let ticket = 0
let token = ''
let relative = props.path && !props.path.startsWith('/') ? props.path : ''
function stop() {
  cancelBrowse(props)
  ++ticket
  loading.value = false
  if (token) {
    void invoke('stop_search', { id: props.host.id, token }).catch(() => {})
    token = ''
    error.value = '搜索已停止'
  }
}
function invalidate() {
  stop()
  switchPage(0)
  report.value = undefined
  entries.value = []
  error.value = ''
}
async function browse(candidate: string, select = '') {
  if (!candidate || props.deep) return
  invalidate()
  const seq = ticket
  if (candidate !== '.' && !fileText(candidate)) {
    error.value = '请输入绝对路径'
    return
  }
  loading.value = true
  path.value = candidate
  try {
    const listing = await browseDirectory(props, props.host.id, candidate)
    if (!listing || seq !== ticket) return
    const [p, items] = listing
    if (relative) {
      const rel = relative
      relative = ''
      return await loadPath(join(p, rel.replace(/^\.\//, '')))
    }
    path.value = dir.value = p
    entries.value = markRaw(items.filter((e) => e.regular || e.dir).map((entry) => ({ dir: p, entry })))
    filter.value = ''
    if (select) {
      selected.value = entries.value.find((v) => v.entry.name === select)
      if (!selected.value) {
        error.value = '未找到该文件'
        filter.value = select
      } else {
        page.value = Math.floor(entries.value.indexOf(selected.value) / size)
        await nextTick()
        if (seq === ticket)
          list.value?.querySelector('[aria-pressed="true"]')?.scrollIntoView({ block: 'nearest' })
      }
    }
  } catch {
    if (seq === ticket) {
      error.value = '目录不可用，请重新选择'
      dir.value = ''
    }
  } finally {
    if (seq === ticket) loading.value = false
  }
}
async function loadPath(full: string): Promise<void> {
  const i = full.lastIndexOf('/')
  await browse(full.slice(0, i) || '/', full.slice(i + 1))
}
async function search() {
  if (loading.value) return stop()
  if (!fileText(path.value)) return
  invalidate()
  const seq = ticket
  const channel = new Channel<Found[]>()
  channel.onmessage = (list) => {
    if (seq === ticket) entries.value.push(...list)
  }
  loading.value = true
  token = crypto.randomUUID()
  try {
    const query = {
      root: path.value,
      pattern: pattern.value,
      min: min.value == null || String(min.value) === '' ? null : Math.round(min.value * 1024),
      max: max.value == null || String(max.value) === '' ? null : Math.round(max.value * 1024),
    }
    const summary = await invoke<Report>('search_remote', { id: props.host.id, token, query, page: channel })
    if (seq === ticket) report.value = summary
  } catch (e) {
    if (seq === ticket) error.value = String(e)
  } finally {
    if (seq === ticket) {
      token = ''
      loading.value = false
    }
  }
}
function choosePath(value: string) {
  path.value = value
  if (!props.deep) void browse(value)
  else invalidate()
}
function pick(result: Found, locate = false) {
  if (props.locked) return
  if (loading.value) stop()
  emit('pick', result.dir, result.entry, locate)
}
function activate(item: Found) {
  if (item.entry.dir && !props.deep) void browse(join(item.dir, item.entry.name))
  else pick(item, props.locate || !!props.deep)
}
function switchPage(index: number) {
  page.value = index
  selected.value = undefined
  if (list.value) list.value.scrollTop = 0
}
function parent() {
  const i = dir.value.lastIndexOf('/')
  void browse(dir.value.slice(0, i) || '/')
}
onMounted(() => {
  if (props.deep) {
    path.value = props.cwd || '/'
    return
  }
  if (props.path && fileText(props.path)) void loadPath(props.path)
  else if (props.cwd) void browse(props.cwd)
})
onBeforeUnmount(stop)
</script>
<template>
  <DialogRoot :open="true" @update:open="!$event && !locked && emit('close')">
    <DialogPortal>
      <DialogOverlay class="ks-overlay" />
      <DialogContent class="ks-modal remote-picker">
        <div class="ks-modal-head">
          <DialogTitle>{{
            deep ? tr('搜索子目录') : locate ? tr('在文件中显示') : tr('从当前目录下载…')
          }}</DialogTitle>
          <DialogClose class="ico" :aria-label="tr('关闭弹窗')"><X /></DialogClose>
        </div>
        <DialogDescription>{{ endpoint(host) }}{{ props.path ? ' · ' + props.path : '' }}</DialogDescription>
        <div class="picker-tools">
          <button
            v-if="!deep"
            class="ico"
            :aria-label="tr('上一级')"
            :disabled="!dir || dir === '/'"
            @click="parent"
          >
            <FolderUp />
          </button>
          <input
            v-model="path"
            :aria-label="tr('选择远程目录')"
            :placeholder="tr('选择远程目录')"
            @input="invalidate"
            @keydown.enter="!$event.isComposing && (deep ? search() : browse(path))"
          />
          <select
            :aria-label="tr('常用位置')"
            value=""
            @change="
              choosePath(($event.target as HTMLSelectElement).value)
              ;($event.target as HTMLSelectElement).value = ''
            "
          >
            <option disabled value="">{{ tr('常用位置') }}</option>
            <option v-if="!deep" value=".">{{ tr('主目录') }}</option>
            <option v-for="p in options" :key="p" :value="p">{{ p }}</option>
          </select>
          <button v-if="!deep" class="ico" :aria-label="tr('转到路径')" @click="browse(path)">
            <CornerDownLeft />
          </button>
        </div>
        <form v-if="deep" class="picker-tools" @input="invalidate" @submit.prevent="search">
          <input
            v-model="pattern"
            :aria-label="tr('名称模式')"
            :placeholder="tr('名称或模式，如 *.log')"
            maxlength="256"
            :disabled="loading"
          />
          <input
            v-model.number="min"
            type="number"
            step="any"
            min="0"
            :aria-label="tr('最小 KiB')"
            :placeholder="tr('最小 KiB')"
            :disabled="loading"
          />
          <input
            v-model.number="max"
            type="number"
            step="any"
            min="0"
            :aria-label="tr('最大 KiB')"
            :placeholder="tr('最大 KiB')"
            :disabled="loading"
          />
          <button class="ks-btn main" :disabled="!fileText(path)">
            {{ loading ? tr('停止搜索') : tr('搜索') }}
          </button>
        </form>
        <div v-else class="picker-tools">
          <Search /><input
            v-model="filter"
            :aria-label="tr('筛选文件')"
            :placeholder="tr('筛选文件')"
            @input="switchPage(0)"
            @keydown.enter="!$event.isComposing && !loading && filtered.length === 1 && activate(filtered[0])"
          />
        </div>
        <div ref="list" class="pick-list">
          <button
            v-for="v in results"
            :key="join(v.dir, v.entry.name)"
            :aria-pressed="v === selected"
            :title="join(v.dir, v.entry.name)"
            @click="selected = v"
            @dblclick="activate(v)"
            @keydown.enter.prevent="activate(v)"
          >
            <component :is="v.entry.dir ? Folder : FileText" /><span
              >{{ v.entry.name }}<small v-if="deep">{{ v.dir }}</small></span
            >
            <small>{{ v.entry.dir ? tr('文件夹') : format(v.entry.size) }}</small>
          </button>
          <p v-if="!results.length">
            {{
              loading
                ? tr('检查中…')
                : error
                  ? message(error)
                  : !path || (!dir && !deep)
                    ? tr('选择远程目录')
                    : deep && !report
                      ? tr('输入条件后开始搜索')
                      : tr('无匹配')
            }}
          </p>
        </div>
        <small v-if="report"
          >{{ tr('已查看 {0} 个目录', report.visited) }} · {{ tr('跳过 {0}', report.skipped) }} ·
          {{ tr('不可读 {0}', report.unreadable) }}
          {{ report.limited ? tr('达到上限，结果不完整') : '' }}</small
        >
        <small v-if="error && results.length">{{ message(error) }}</small>
        <footer>
          <small>{{ countLabel('项', filtered.length) }}</small>
          <template v-if="filtered.length > size"
            ><button class="ks-btn" :disabled="!page" @click="switchPage(page - 1)">{{ tr('上一页') }}</button
            ><button
              class="ks-btn"
              :disabled="(page + 1) * size >= filtered.length"
              @click="switchPage(page + 1)"
            >
              {{ tr('下一页') }}
            </button></template
          >
          <button class="ks-btn" :disabled="!selected || locked" @click="selected && pick(selected, true)">
            <FolderOpen />{{ tr('定位') }}
          </button>
          <button class="ks-btn main" :disabled="!selected || locked" @click="selected && pick(selected)">
            <ArrowDownToLine />{{ tr('下载到…') }}
          </button>
        </footer>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
<style scoped>
.remote-picker {
  width: min(660px, 94vw);
}
.picker-tools {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 8px 0;
}
.picker-tools input,
.picker-tools select {
  height: 32px;
  color: var(--ink);
  background: var(--wash);
  border: 1px solid var(--edge);
  padding: 0 8px;
  border-radius: 5px;
  font-size: var(--small);
  min-width: 0;
}
.picker-tools input {
  flex: 1;
}
.picker-tools select,
.picker-tools input[type='number'] {
  max-width: 112px;
}
.pick-list {
  height: min(320px, 40vh);
  overflow: auto;
  padding: 4px 0;
  border-block: 1px solid var(--line);
}
.pick-list button {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 8px;
  width: 100%;
  text-align: left;
  border-radius: 4px;
  font-size: var(--small);
}
.pick-list button:hover {
  background: var(--wash);
}
.pick-list button[aria-pressed='true'] {
  background: var(--select);
}
.pick-list span,
.pick-list small {
  display: block;
  white-space: nowrap;
  text-overflow: ellipsis;
  overflow: hidden;
}
.pick-list span {
  flex: 1;
}
.remote-picker small,
.pick-list p {
  color: var(--sub);
  font-size: var(--caption);
}
.pick-list p {
  text-align: center;
  margin-top: 24px;
}
.remote-picker footer {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 12px;
}
.remote-picker footer small {
  margin-right: auto;
}
</style>
