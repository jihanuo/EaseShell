<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, triggerRef, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { ArrowDownUp, ChevronLeft, ChevronRight, FolderOpen, FolderSync, Search, X } from '@lucide/vue'
import { language, message, tr, countLabel } from '../i18n'
import { displaySize } from '../settings'
import RemoteFolders from './RemoteFolders.vue'
import {
  Selection,
  allowed,
  counts,
  matches,
  overlaps,
  remotePath,
  restoreTasks,
  type End,
  type Row,
  type SyncHost,
  type SyncStart,
  type Task,
} from './review'
const props = defineProps<{ hosts: SyncHost[]; request: SyncStart }>()
const emit = defineEmits<{ refresh: [id: string]; visible: [open: boolean]; close: [] }>()
const t = (zh: string, en: string) => (language.value === 'en' ? en : zh)
const dialog = ref<HTMLDialogElement>()
const list = ref<HTMLElement>()
const savedList = ref<HTMLDetailsElement>()
const ends = ref<End[]>([])
const local = (): End => ({ id: '', path: '' })
const side = (i: number) => (i ? t('目标', 'To') : t('来源', 'From'))
const exclude = ref('')
const strict = ref(true)
const busy = ref<'' | 'apply' | 'scan'>('')
const paused = ref(false)
const hidden = ref(false)
const status = ref('')
const note = ref('')
const token = ref('')
const rows = shallowRef<Row[]>([])
const selected = shallowRef(new Selection())
const page = ref(0)
const filter = ref('')
const query = ref('')
const confirmReplace = ref(false)
const browsing = ref<number>()
const online = (id: string) => props.hosts.find((h) => h.id === id)
const browserHost = computed(() =>
  browsing.value == null ? undefined : online(ends.value[browsing.value]?.id),
)
const key = 'ease:folder-sync:1'
const tasks = ref<Task[]>([])
try {
  tasks.value = restoreTasks(localStorage.getItem(key) || '[]')
} catch {}
function errorText(e: unknown) {
  const reason = String(e)
  const known: Record<string, string> = {
    Busy: t('已有同步任务在运行', 'Another sync is running'),
    Expired: t('请重新比较目录', 'Compare the folders again'),
    'Transfer in progress': t(
      '文件正在传输，请稍后重试',
      'A transfer is in progress. Try again when it finishes.',
    ),
    'Overlapping roots': t('请选择两个互不包含的目录', 'Choose folders that do not overlap'),
    'Absolute path required': tr('请输入绝对路径'),
    'Reconnect and compare again': t('请重新连接后比较目录', 'Reconnect and compare the folders again'),
    'Reselect local folder': t('请重新选择本机目录', 'Choose the local folder again'),
    'Incomplete sync. Run a full comparison.': t(
      '上次同步未完成，请先完整比较',
      'Previous sync incomplete. Run a full comparison.',
    ),
    Cancelled: t('已取消', 'Cancelled'),
    'File changed during scan': t('比较期间文件有变化，请重新比较', 'A file changed. Compare again.'),
    'Entry disappeared': t('文件已移除，请重新比较', 'A file disappeared. Compare again.'),
    'Directory limit exceeded': t(
      '目录超过 10 万项，请选择子目录',
      'Over 100,000 entries. Choose a subfolder.',
    ),
    'Scan limit exceeded': t('扫描超过 10 万项，请缩小范围', 'Over 100,000 entries. Narrow the scan.'),
    'Permission denied': t('无法访问目录，请检查权限', 'Permission denied. Check folder permissions.'),
    'Target changed': t('目标已变化，请重新比较', 'Destination changed. Compare again.'),
    'Source disappeared': t('来源文件已移除', 'Source file removed'),
    'Protected target': t('目标文件受保护', 'Protected destination'),
  }
  const part = reason.lastIndexOf(': ')
  if (part >= 0 && Object.hasOwn(known, reason.slice(part + 2)))
    return reason.slice(0, part) + ' · ' + known[reason.slice(part + 2)]
  return Object.hasOwn(known, reason) ? known[reason] : message(reason)
}
const blockedReason = computed(() => {
  if (!props.hosts.length) return t('请先连接一台主机', 'Connect to a host first')
  if (!ends.value.some((e) => e.id)) return t('请选择一台远程主机', 'Choose a remote host')
  for (const e of ends.value) {
    if (e.id && !online(e.id)) return t('主机已断开，请重新连接', 'Host offline. Reconnect to continue.')
    if (e.id && e.path && !remotePath(e.path)) return tr('请输入绝对路径')
  }
  return overlaps(ends.value) ? errorText('Overlapping roots') : ''
})
const valid = computed(
  () => !blockedReason.value && ends.value.length === 2 && ends.value.every((e) => !!e.path),
)
const labels = computed<Record<string, string>>(() => ({
  create: t('新增', 'Add'),
  mkdir: t('新建目录', 'New folder'),
  replace: t('同名文件', 'Replace'),
  conflict: t('目标已变', 'Conflict'),
  update: t('更新', 'Update'),
  keep: t('仅目标有', 'Keep'),
  blocked: t('不支持', 'Blocked'),
}))
const pageSize = 100
const totals = computed(() => counts(rows.value))
const filtered = computed(() =>
  filter.value === 'selected'
    ? matches(rows.value, '', query.value, selected.value.ids)
    : matches(rows.value, filter.value, query.value),
)
const pages = computed(() => Math.max(1, Math.ceil(filtered.value.length / pageSize)))
const outsideFilter = computed(() => {
  if (filtered.value === rows.value) return 0
  const ids = selected.value.ids
  if (filter.value === 'selected') return ids.size - filtered.value.length
  if (!ids.size) return 0
  let outside = ids.size
  for (const r of filtered.value) if (ids.has(r.index)) outside--
  return outside
})
function reviewSelected() {
  filter.value = 'selected'
  query.value = ''
}
const visible = computed(() => filtered.value.slice(page.value * pageSize, (page.value + 1) * pageSize))
const canIsolate = computed(
  () =>
    !!(query.value.trim() || (filter.value && filter.value !== 'selected')) && filtered.value.some(allowed),
)
const canRun = computed(
  () =>
    valid.value &&
    !!token.value &&
    !outsideFilter.value &&
    selected.value.ids.size > 0 &&
    (!selected.value.replacements || confirmReplace.value),
)
watch([filter, query], () => {
  page.value = 0
  if (outsideFilter.value) confirmReplace.value = false
})
watch(pages, (n) => (page.value = Math.min(page.value, n - 1)))
watch([page, filter, query], () => list.value?.scrollTo(0, 0), { flush: 'post' })
function selectOne(r: Row, checked: boolean) {
  selected.value.set(r, checked)
  confirmReplace.value = false
  triggerRef(selected)
}
function selectBatch(mode: 'none' | 'default' | 'matches') {
  const next = mode === 'default' ? Selection.defaults(rows.value) : new Selection()
  if (mode === 'matches') for (const r of filtered.value) next.set(r, true)
  selected.value = next
  confirmReplace.value = false
}
function release(plan: string, roots: string[] = []) {
  if (plan || roots.length) void invoke('sync_release', { plan, roots }).catch(() => {})
}
function reset() {
  release(token.value)
  token.value = ''
  rows.value = []
  selectBatch('none')
  page.value = 0
  query.value = ''
  filter.value = ''
  note.value = ''
}
watch([ends, exclude, strict], reset, { deep: true, flush: 'sync' })
const grants = () => ends.value.filter((e) => !e.id && e.path).map((e) => e.path)
watch(grants, (now, before) =>
  release(
    '',
    before.filter((id) => !now.includes(id)),
  ),
)
const connections = computed(() =>
  JSON.stringify(
    ends.value.map((e) => (e.id ? [e.id, online(e.id)?.generation, online(e.id)?.address] : null)),
  ),
)
watch(connections, () => {
  if (browsing.value != null) browsing.value = undefined
  if (token.value && !busy.value) reset()
})
onBeforeUnmount(() => release(token.value, grants()))
function show() {
  hidden.value = false
  emit('visible', true)
  dialog.value?.showModal()
}
function launch() {
  if (!busy.value) {
    const a = props.request.from || (props.hosts[0] ? { id: props.hosts[0].id, path: '' } : local())
    ends.value = [{ ...a }, { ...(props.request.to || local()) }]
    browsing.value = undefined
    exclude.value = ''
    strict.value = true
  }
  show()
}
onMounted(launch)
watch(() => props.request, launch)
function close() {
  if (browsing.value != null) return finishBrowse()
  hidden.value = !!busy.value
  dialog.value?.close()
  emit('visible', false)
  if (!hidden.value) emit('close')
}
function finishBrowse(path?: string) {
  const index = browsing.value
  if (index == null) return
  if (path && browserHost.value) ends.value[index].path = path
  browsing.value = undefined
  nextTick(() => dialog.value?.querySelector<HTMLButtonElement>('[data-browse="' + index + '"]')?.focus())
}
function writeTasks(next: Task[]) {
  try {
    localStorage.setItem(key, JSON.stringify(next))
    tasks.value = next
    return true
  } catch {
    note.value = t('无法保存任务，请检查本地存储', 'Could not save task. Check local storage.')
    return false
  }
}
function save() {
  const task: Task = {
    ends: ends.value.map((e) => ({
      id: e.id,
      path: e.id ? e.path : '',
      label: e.id ? online(e.id)?.name : e.label,
    })),
    strict: strict.value,
    exclude: exclude.value,
  }
  const next = [task, ...tasks.value.filter((old) => JSON.stringify(old) !== JSON.stringify(task))].slice(
    0,
    25,
  )
  if (writeTasks(next)) note.value = t('任务已保存', 'Task saved')
}
function restore(task: Task) {
  ends.value = task.ends.map((e) => ({ ...e }))
  strict.value = task.strict
  exclude.value = task.exclude
  if (savedList.value) savedList.value.open = false
}
const name = (e: End) =>
  e.id
    ? (online(e.id)?.name || e.label || t('未连接', 'Offline')) + ' ' + e.path
    : t('本机', 'Local') + ' ' + (e.label || '')
function changeHost(i: number, event: Event) {
  ends.value[i] = { id: (event.target as HTMLSelectElement).value, path: '' }
}
async function pick(e: End) {
  try {
    const pair = await invoke<[string, string] | null>('sync_pick')
    if (!pair) return
    if (!ends.value.includes(e) || e.id || busy.value || !dialog.value?.open) return release('', [pair[0]])
    e.path = pair[0]
    e.label = pair[1]
  } catch (e) {
    note.value = errorText(e)
  }
}
let operation = 0
let readingStatus = false
async function control(action: string) {
  if (!busy.value || (action === 'status' && readingStatus)) return
  const current = operation
  if (action === 'status') readingStatus = true
  try {
    const progress = await invoke<string>('sync_control', { action })
    if (current !== operation || !busy.value) return
    status.value = progress
    if (action === 'pause' || action === 'resume') paused.value = action === 'pause'
  } catch (e) {
    if (current === operation) note.value = errorText(e)
  } finally {
    if (action === 'status') readingStatus = false
  }
}
async function run(apply: boolean) {
  if (busy.value || !valid.value || (apply && !canRun.value)) return
  operation++
  busy.value = apply ? 'apply' : 'scan'
  paused.value = false
  status.value = ''
  note.value = ''
  const start = connections.value
  const timer = setInterval(() => control('status'), 500)
  try {
    if (!apply) {
      reset()
      const [id, items] = await invoke<[string, Row[]]>('sync_scan', {
        ends: ends.value.map(({ id, path }) => ({ id, path })),
        strict: strict.value,
        exclude: exclude.value
          .split(',')
          .map((s) => s.trim())
          .filter(Boolean),
      })
      if (start !== connections.value) {
        release(id)
        note.value = errorText('Reconnect and compare again')
        return
      }
      token.value = id
      rows.value = items
      selectBatch('default')
      if (!items.length)
        note.value = strict.value
          ? t('两个目录内容一致', 'Folders match')
          : t('快速比较未发现变化', 'No changes detected in quick mode')
    } else {
      const id = token.value
      const summary = countLabel('项', selected.value.ids.size) + ' · ' + displaySize(selected.value.bytes)
      const issues = await invoke<string[]>('sync_apply', { id, selected: [...selected.value.ids] })
      note.value = issues.length
        ? t('已停止，请核对后重新比较。', 'Stopped. Review and compare again. ') +
          issues.map(errorText).join(' ')
        : t('同步完成', 'Sync complete') + ' · ' + summary
    }
  } catch (e) {
    note.value = errorText(e)
  } finally {
    clearInterval(timer)
    busy.value = ''
    if (apply) {
      emit('refresh', ends.value[1].id)
      release(token.value)
      token.value = ''
      rows.value = []
      selectBatch('none')
    }
  }
}
</script>
<template>
  <button v-if="hidden" class="sync-chip" @click="show">
    <FolderSync :size="16" />{{
      busy
        ? busy === 'scan'
          ? t('正在比较', 'Comparing')
          : t('同步中', 'Syncing')
        : t('查看同步结果', 'View sync result')
    }}
  </button>
  <dialog ref="dialog" aria-labelledby="sync-title" @cancel.prevent="close">
    <header>
      <FolderSync :size="18" />
      <strong id="sync-title">{{
        browserHost ? t('选择远程目录', 'Choose remote folder') : t('同步文件夹', 'Sync folders')
      }}</strong>
      <button class="icon" :aria-label="tr('关闭弹窗')" @click="close"><X /></button>
    </header>
    <RemoteFolders
      v-if="browserHost && browsing != null"
      :initial="ends[browsing].path"
      :host="browserHost"
      @choose="finishBrowse"
      @cancel="finishBrowse()"
    />
    <template v-else>
      <fieldset :disabled="!!busy" class="setup">
        <details v-if="tasks.length" ref="savedList">
          <summary>{{ t('已保存的任务', 'Saved tasks') }} · {{ tasks.length }}</summary>
          <div v-for="(task, i) in tasks" :key="i" class="line saved">
            <button class="grow" :title="task.ends.map(name).join(' → ')" @click="restore(task)">
              {{ task.ends.map(name).join(' → ') }}
            </button>
            <button @click="writeTasks(tasks.filter((_, n) => i !== n))">{{ t('移除', 'Remove') }}</button>
          </div>
        </details>
        <div class="endpoints">
          <div v-for="(e, i) in ends" :key="i" class="endpoint">
            <label :for="'sync-side-' + i">{{ side(i) }}</label>
            <select
              :id="'sync-side-' + i"
              :value="e.id"
              @change="changeHost(i, $event)"
              :title="online(e.id)?.address"
            >
              <option value="">{{ t('本机', 'Local') }}</option>
              <option v-if="e.id && !online(e.id)" :value="e.id" disabled>
                {{ e.label || t('未连接', 'Offline') }}
              </option>
              <option v-for="h in hosts" :key="h.id" :value="h.id">
                {{ h.name
                }}{{ hosts.some((x) => x.name === h.name && x.id !== h.id) ? ' · ' + h.address : '' }}
              </option>
            </select>
            <div v-if="e.id" class="location">
              <input
                v-model="e.path"
                :aria-label="i ? t('目标目录', 'Destination folder') : t('来源目录', 'Source folder')"
                placeholder="/home/user"
                :title="e.path"
                autocomplete="off"
                spellcheck="false"
              />
              <button
                :data-browse="i"
                class="icon"
                :disabled="!online(e.id)"
                :title="t('浏览远程目录', 'Browse remote folders')"
                :aria-label="i ? t('浏览目标目录', 'Browse destination') : t('浏览来源目录', 'Browse source')"
                @click="browsing = i"
              >
                <FolderOpen />
              </button>
            </div>
            <button v-else class="local grow" :title="e.label" @click="pick(e)">
              <FolderOpen /><span>{{
                e.path ? e.label : t('选择本机目录', 'Choose local folder') + (e.label ? ' · ' + e.label : '')
              }}</span>
            </button>
          </div>
          <button
            class="icon swap"
            :title="t('交换两端', 'Swap')"
            :aria-label="t('交换两端', 'Swap')"
            @click="ends.reverse()"
          >
            <ArrowDownUp />
          </button>
        </div>
        <div class="line options">
          <select
            v-model="strict"
            :aria-label="t('比较方式', 'Comparison mode')"
            :title="
              strict
                ? t('逐个比较文件内容', 'Compare file contents')
                : t('大小和时间未变时复用上次结果', 'Reuse hashes when size and time match')
            "
          >
            <option :value="true">{{ t('完整比较', 'Full comparison') }}</option>
            <option :value="false">{{ t('快速比较', 'Quick comparison') }}</option>
          </select>
          <input
            class="grow"
            v-model="exclude"
            :aria-label="t('排除', 'Exclude')"
            :placeholder="t('排除 .git, *.log', 'Exclude .git, *.log')"
          />
          <button :disabled="!valid || ends.some((e) => e.id.startsWith('temp:'))" @click="save">
            {{ t('保存任务', 'Save task') }}
          </button>
        </div>
        <small class="info" :class="{ error: !!blockedReason }" role="status">{{
          blockedReason ||
          (strict
            ? t('按内容比较，保留目标独有文件', 'Compare contents and keep destination-only files')
            : t(
                '大小和修改时间未变时复用上次结果',
                'Reuse previous results when size and modification time match',
              ))
        }}</small>
      </fieldset>
      <template v-if="token && rows.length && !busy">
        <div class="line tools">
          <select v-model="filter" :aria-label="t('差异类型', 'Change type')">
            <option value="">{{ t('全部', 'All') }} · {{ rows.length }}</option>
            <option value="selected">{{ t('已选', 'Selected') }} · {{ selected.ids.size }}</option>
            <template v-for="(label, k) in labels" :key="k">
              <option v-if="totals.has(k)" :value="k">{{ label }} · {{ totals.get(k) }}</option>
            </template>
          </select>
          <label class="grow find">
            <Search /><input
              type="search"
              v-model="query"
              :aria-label="t('筛选路径', 'Filter paths')"
              :placeholder="t('筛选路径', 'Filter paths')"
            />
          </label>
          <button v-if="canIsolate" @click="selectBatch('matches')">
            {{ t('只选匹配项', 'Select matches only') }}
          </button>
          <button @click="selectBatch('default')">{{ t('默认选择', 'Defaults') }}</button>
          <button :disabled="!selected.ids.size" @click="selectBatch('none')">
            {{ t('清空', 'Clear') }}
          </button>
        </div>
        <section ref="list" :aria-label="t('同步差异', 'Sync differences')">
          <label v-for="r in visible" :key="r.index" :class="{ muted: !allowed(r) }">
            <input
              type="checkbox"
              :disabled="!allowed(r)"
              :checked="selected.ids.has(r.index)"
              @change="selectOne(r, ($event.target as HTMLInputElement).checked)"
            />
            <span class="grow" :title="r.path">{{ r.path }}</span>
            <small>{{
              ['mkdir', 'keep', 'blocked'].includes(r.action) ? '—' : displaySize(Number(r.size))
            }}</small>
            <em :class="r.action">{{ labels[r.action] || labels.blocked }}</em>
          </label>
          <p v-if="!visible.length" class="empty">{{ tr('无匹配') }}</p>
        </section>
        <div class="summary line">
          <span>{{ countLabel('项', filtered.length) }}</span>
          <div class="line" v-if="pages > 1">
            <button class="icon" :aria-label="tr('上一页')" :disabled="!page" @click="page--">
              <ChevronLeft />
            </button>
            <span>{{ page + 1 }} / {{ pages }}</span>
            <button class="icon" :aria-label="tr('下一页')" :disabled="page + 1 >= pages" @click="page++">
              <ChevronRight />
            </button>
          </div>
          <span v-if="outsideFilter" class="outside" role="status">
            {{ t('筛选外已选 ' + outsideFilter + ' 项', outsideFilter + ' selected outside filter') }}
          </span>
          <span class="amount"
            >{{ t('已选', 'Selected') }} {{ countLabel('项', selected.ids.size) }} ·
            {{ displaySize(selected.bytes) }}</span
          >
        </div>
        <label v-if="selected.replacements && !outsideFilter" class="line confirm">
          <input type="checkbox" v-model="confirmReplace" />
          {{ t('确认替换或恢复目标文件', 'Confirm replacements or restores') }} · {{ selected.replacements }}
        </label>
      </template>
      <p v-if="note || busy" role="status" class="progress">
        {{
          busy
            ? (busy === 'scan' ? t('正在比较', 'Comparing') : t('正在同步', 'Syncing')) + ' ' + status
            : note
        }}
      </p>
      <footer class="line">
        <!-- Keep the pointer target mounted across progress changes. Replacing a
             hovered button in WebView2 can retain the entire detached dialog. -->
        <button v-show="busy === 'apply'" @click="control(paused ? 'resume' : 'pause')">
          {{ paused ? t('继续', 'Resume') : t('当前文件后暂停', 'Pause after file') }}
        </button>
        <button v-show="busy" @click="control('cancel')">{{ t('取消', 'Cancel') }}</button>
        <button v-show="!busy" :disabled="!valid" :class="{ primary: !rows.length }" @click="run(false)">
          {{ t('比较差异', 'Compare') }}
        </button>
        <button v-show="!busy && outsideFilter" :class="{ primary: outsideFilter }" @click="reviewSelected">
          {{ t('查看全部已选', 'Review selection') }} · {{ selected.ids.size }}
        </button>
        <button
          v-show="!busy && rows.length && !outsideFilter"
          :class="{ primary: rows.length && !outsideFilter }"
          :disabled="!canRun"
          @click="run(true)"
        >
          {{ t('同步所选', 'Sync selected') }} · {{ selected.ids.size }}
        </button>
      </footer>
    </template>
  </dialog>
</template>
<style scoped>
dialog {
  box-sizing: border-box;
  width: min(750px, 95vw);
  max-height: 92vh;
  margin: auto;
  padding: 16px 22px 18px;
  border: 1px solid var(--line);
  border-radius: 10px;
  box-shadow: var(--shadow);
  background: var(--paper);
  color: var(--ink);
  font-size: var(--ui-size);
  overflow: auto;
}
dialog::backdrop {
  background: #0007;
}
header,
.line,
.location,
.local,
.find,
section label,
.icon {
  display: flex;
  align-items: center;
  gap: 8px;
}
header strong {
  flex: 1;
  font-weight: 600;
}
header > svg,
.local > svg,
.location svg {
  color: var(--accent);
}
fieldset {
  border: none;
  margin: 14px 0;
  padding: 0;
  min-width: 0;
}
button,
input,
select {
  font: inherit;
  color: inherit;
  background: var(--wash);
  padding: 6px 9px;
  border-radius: 5px;
  border: 0;
  min-width: 0;
}
button,
summary {
  cursor: pointer;
}
button {
  background: transparent;
  white-space: nowrap;
}
button:enabled:hover,
section label:not(.muted):hover {
  background: var(--row);
}
button:disabled {
  opacity: 0.42;
  cursor: default;
}
button:focus-visible,
input:focus-visible,
select:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: -2px;
}
input[type='checkbox'] {
  accent-color: var(--action);
  margin: 0;
  flex: none;
}
option {
  background: var(--paper);
}
svg {
  width: 16px;
  height: 16px;
  flex: none;
}
.icon {
  justify-content: center;
  padding: 6px;
  color: var(--sub);
}
.endpoints {
  position: relative;
  display: grid;
  gap: 8px;
  padding-right: 36px;
}
.endpoint {
  display: grid;
  gap: 8px;
  align-items: center;
  grid-template-columns: 3em minmax(96px, 26%) minmax(0, 1fr);
}
.swap {
  position: absolute;
  right: 0;
  top: 50%;
  transform: translateY(-50%);
  background: var(--wash);
}
.location,
.find,
.local {
  background: var(--wash);
  min-width: 0;
  border-radius: 5px;
}
.location input,
.find input {
  background: transparent;
  min-width: 0;
  flex: 1;
}
.location .icon {
  margin-right: 3px;
}
.options {
  margin-top: 10px;
}
.options select,
.tools select {
  max-width: 40%;
}
.grow,
.local span {
  flex: 1;
  min-width: 0;
  text-align: left;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.options button,
.tools button {
  color: var(--accent);
}
small,
summary,
.endpoint label,
.summary,
.empty {
  font-size: var(--small);
  color: var(--sub);
}
.info {
  display: block;
  font-size: var(--caption);
  margin-top: 9px;
}
.info.error {
  color: var(--danger);
}
summary {
  padding-bottom: 8px;
}
details {
  overflow: auto;
  max-height: 22vh;
}
details[open] {
  border-bottom: 1px solid var(--line);
  margin-bottom: 10px;
}
.find {
  gap: 0;
  padding-left: 10px;
  color: var(--sub);
}
.find input {
  color: var(--ink);
}
.tools {
  border-top: 1px solid var(--line);
  padding-top: 12px;
  font-size: var(--small);
  gap: 5px;
  flex-wrap: wrap;
}
.tools .grow {
  min-width: 110px;
}
section {
  overflow: auto;
  max-height: clamp(105px, calc(90vh - 440px), 330px);
  margin: 8px 0;
  border-block: 1px solid var(--line);
}
section label {
  padding: 6px 5px;
  gap: 10px;
  cursor: pointer;
  border-radius: 4px;
}
section small {
  text-align: right;
  font-variant-numeric: tabular-nums;
}
em {
  width: 7em;
  text-align: right;
  font-style: normal;
  font-size: var(--small);
  color: var(--accent);
}
.muted,
.muted em {
  color: var(--sub);
  cursor: default;
}
.conflict,
.replace {
  color: var(--danger);
}
.empty {
  text-align: center;
  padding: 18px;
}
.summary {
  min-height: 28px;
  font-variant-numeric: tabular-nums;
  flex-wrap: wrap;
}
.amount {
  margin-left: auto;
}
.outside {
  padding: 3px 5px;
  color: var(--accent);
}
.confirm {
  font-size: var(--small);
  padding: 7px 0;
  color: var(--body);
  cursor: pointer;
}
.progress {
  overflow-wrap: anywhere;
  margin-top: 12px;
  color: var(--body);
  font-size: var(--small);
}
footer {
  justify-content: flex-end;
  margin-top: 14px;
}
footer button {
  background: var(--wash);
  padding: 7px 14px;
}
.primary,
.primary:enabled:hover {
  color: var(--on-action, #fff);
  background: var(--action);
}
.sync-chip {
  position: fixed;
  bottom: 36px;
  right: 18px;
  z-index: 1000;
  background: var(--paper);
  box-shadow: var(--shadow);
  display: flex;
  gap: 8px;
  align-items: center;
}
@media (max-width: 560px) {
  dialog {
    padding: 12px;
  }
  .endpoint {
    grid-template-columns: 3em minmax(0, 1fr);
  }
  .location,
  .local {
    grid-column: 1 / -1;
  }
  .options {
    flex-wrap: wrap;
  }
  .options .grow {
    min-width: 108px;
  }
  section label {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 4px 8px;
  }
  section label span {
    grid-column: 2/-1;
  }
  section label small {
    grid-column: 2;
    text-align: left;
  }
  em {
    width: auto;
  }
  .tools select {
    max-width: 52%;
  }
}
</style>
