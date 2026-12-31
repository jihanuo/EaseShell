<script setup lang="ts">
import { computed, ref, nextTick, watch, onBeforeUnmount } from 'vue'
import {
  ArrowDownToLine,
  ArrowUpFromLine,
  ArrowUp,
  Check,
  ChevronRight,
  ChevronDown,
  Copy,
  Ellipsis,
  File,
  FilePlus,
  Folder,
  FolderOpen,
  FolderPlus,
  Info,
  Link2,
  Pencil,
  Plus,
  RefreshCw,
  Search,
  ShieldCheck,
  Star,
  Trash2,
  X,
  Eye,
  FolderInput,
  Files,
  Clock,
} from '@lucide/vue'
import { type Entry } from './workspace'
import FileWindow from './FileWindow.vue'
import type { RowWindow } from './fileRows'
import { displaySize, displayTime } from './settings'
import { message, tr, countLabel } from './i18n'
import PhoneSheet from './PhoneSheet.vue'

const props = defineProps<{
  path: string
  request: number
  rows: Entry[]
  loading: boolean
  error: string
  hidden: boolean
  busy: boolean
  temporary: boolean
  share: boolean
  places: string[]
  highlight?: string
}>()
const selected = defineModel<string[]>('selected', { required: true })
const filter = defineModel<string>('filter', { required: true })
const emit = defineEmits<{
  nav: [path: string]
  action: [kind: string]
  dismiss: []
  sheet: [value: boolean]
}>()
const mode = ref<'' | 'files' | 'new' | 'places' | 'more'>('')
const search = ref(false)
const input = ref<HTMLInputElement>(),
  list = ref<HTMLElement>()
const pathDraft = ref('')
const selectedNames = computed(() => new Set(selected.value))
const selection = computed(() =>
  selectedNames.value.size ? props.rows.filter((e) => selectedNames.value.has(e.name)) : [],
)
let fileWindow: RowWindow | undefined
function bindWindow(api?: RowWindow) {
  fileWindow = api
}
const one = computed(() => (selection.value.length === 1 ? selection.value[0] : undefined))
const usable = computed(() => selection.value.length > 0 && selection.value.every((e) => e.regular || e.dir))
const frozen = computed(() => props.busy || props.loading || !!props.error)
function navigate(path: string) {
  mode.value = ''
  selected.value = []
  search.value = false
  filter.value = ''
  if (!frozen.value && path.trim()) emit('nav', path)
}
function up() {
  navigate(props.path.slice(0, props.path.lastIndexOf('/')) || '/')
}
function act(kind: string) {
  mode.value = ''
  if (!props.busy) emit('action', kind)
}
function viewPlaces() {
  pathDraft.value = props.path
  mode.value = 'places'
}
function toggleSearch() {
  search.value = !search.value
  filter.value = ''
  selected.value = []
  if (search.value) nextTick(() => input.value?.focus())
}
function cancelSelection() {
  mode.value = ''
  selected.value = []
}
function more(e: Entry) {
  if (!selected.value.includes(e.name)) selected.value = [e.name]
  mode.value = 'files'
}
function toggle(e: Entry) {
  selected.value = selected.value.includes(e.name)
    ? selected.value.filter((n) => n !== e.name)
    : [...selected.value, e.name]
}
let press = 0,
  x = 0,
  y = 0,
  suppress = false
function begin(e: PointerEvent, item: Entry) {
  clearTimeout(press)
  suppress = false
  if (e.pointerType !== 'touch' || !e.isPrimary) return
  x = e.clientX
  y = e.clientY
  press = window.setTimeout(() => {
    suppress = true
    toggle(item)
  }, 470)
}
function endPress() {
  clearTimeout(press)
}
function move(e: PointerEvent) {
  if (Math.abs(e.clientY - y) + Math.abs(e.clientX - x) > 9) clearTimeout(press)
}
function tap(e: Entry) {
  if (suppress) {
    suppress = false
    return
  }
  if (selected.value.length) toggle(e)
  else if (e.dir) navigate((props.path === '/' ? '' : props.path) + '/' + e.name)
  else more(e)
}
function details(item: Entry) {
  const size = item.dir ? tr('文件夹') : item.regular ? displaySize(item.size) : tr('特殊文件')
  return item.modified ? [size, displayTime(item)].join(' · ') : size
}
function back() {
  if (mode.value) {
    mode.value = ''
    return true
  }
  if (selected.value.length) {
    selected.value = []
    return true
  }
  if (search.value) {
    toggleSearch()
    return true
  }
  if (!frozen.value && props.path !== '/') {
    up()
    return true
  }
  return false
}
defineExpose({ back })
watch(mode, (s) => emit('sheet', !!s), { flush: 'sync' })
watch(
  () => props.request,
  () => {
    mode.value = ''
    clearTimeout(press)
    suppress = false
  },
)
watch(
  () => props.path,
  () => {
    if (list.value) list.value.scrollTop = 0
    search.value = false
  },
)
watch(filter, () => {
  if (list.value) list.value.scrollTop = 0
})
watch([() => props.highlight, () => props.loading], () =>
  nextTick(() => {
    if (!props.loading && props.highlight)
      fileWindow?.reveal(
        props.rows.findIndex((e) => e.name === props.highlight),
        true,
      )
  }),
)
onBeforeUnmount(() => {
  clearTimeout(press)
  emit('sheet', false)
})

let from: number | undefined
const distance = ref(0)
function startPull(e: TouchEvent) {
  from = e.touches.length === 1 && !list.value?.scrollTop && !frozen.value ? e.touches[0].clientY : undefined
}
function pull(e: TouchEvent) {
  if (from === undefined) return
  if (e.touches.length !== 1 || list.value?.scrollTop) {
    from = undefined
    distance.value = 0
    return
  }
  distance.value = Math.min(66, Math.max(0, (e.touches[0].clientY - from) * 0.48))
  if (distance.value > 6) clearTimeout(press)
}
function finishPull() {
  if (distance.value >= 48 && !frozen.value) act('refresh')
  from = undefined
  distance.value = 0
}
</script>
<template>
  <section class="phone-files" :aria-label="tr('文件')">
    <div v-if="share" class="p-offer">
      <ArrowUpFromLine /><span>{{ tr('有文件待接收') }}</span>
      <button class="p-link" :disabled="frozen" @click="act('shared')">{{ tr('上传到此目录…') }}</button>
      <button class="p-ico" :aria-label="tr('忽略')" @click="emit('dismiss')"><X /></button>
    </div>
    <div class="p-path">
      <button class="p-ico" :disabled="frozen || path === '/'" :aria-label="tr('上一级')" @click="up">
        <ArrowUp />
      </button>
      <form v-if="search" class="p-query" @submit.prevent="input?.blur()">
        <input
          :placeholder="tr('搜索当前目录')"
          :aria-label="tr('搜索文件')"
          ref="input"
          type="search"
          v-model="filter"
          @input="selected = []"
          autocorrect="off"
          autocapitalize="off"
        />
      </form>
      <button
        v-else
        class="p-location"
        :disabled="frozen"
        :aria-label="tr('选择远程目录')"
        @click="viewPlaces"
      >
        <span dir="rtl"
          ><bdi>{{ path || '/' }}</bdi></span
        ><ChevronDown />
      </button>
      <button class="p-ico" :aria-label="search ? tr('关闭搜索') : tr('搜索文件')" @click="toggleSearch">
        <component :is="search ? X : Search" />
      </button>
    </div>
    <div
      class="phone-scroll p-files"
      ref="list"
      @touchstart.passive="startPull"
      @touchmove.passive="pull"
      @touchend="finishPull"
      @touchcancel="distance = 0"
    >
      <div
        class="p-refresh"
        v-if="distance || loading"
        :style="{ height: loading ? '38px' : distance + 'px' }"
      >
        <RefreshCw :class="{ spin: loading }" />{{
          loading ? tr('正在读取目录…') : distance >= 48 ? tr('松开刷新') : tr('下拉刷新')
        }}
      </div>
      <div v-if="error" class="p-empty">
        <p>{{ message(error) }}</p>
        <button class="p-primary" @click="act('reconnect')">{{ tr('重新连接') }}</button>
      </div>
      <template v-else>
        <div v-if="!rows.length && !loading" class="p-empty">
          <FolderOpen />
          <p>{{ filter ? tr('没有匹配的文件') : tr('此文件夹为空') }}</p>
        </div>
        <FileWindow :items="rows" @ready="bindWindow" v-slot="{ visible }">
          <div
            v-for="e in visible"
            :key="e.name"
            class="p-row"
            :class="{ delivered: e.name === highlight, chosen: selectedNames.has(e.name) }"
            :data-file="e.name"
            @contextmenu.prevent="!suppress && more(e)"
          >
            <button
              class="p-main"
              :disabled="frozen"
              :aria-pressed="selectedNames.has(e.name)"
              @click="tap(e)"
              @pointerdown="begin($event, e)"
              @pointerup="endPress"
              @pointercancel="endPress"
              @pointermove="move"
            >
              <span class="p-glyph" :class="{ folder: e.dir }"
                ><Check v-if="selectedNames.has(e.name)" /><Folder v-else-if="e.dir" /><File v-else
              /></span>
              <span
                ><b>{{ e.name }}</b
                ><small>{{ details(e) }}</small></span
              >
            </button>
            <button class="p-ico" :aria-label="tr('{0} 的操作', e.name)" :disabled="frozen" @click="more(e)">
              <Ellipsis />
            </button>
          </div>
        </FileWindow>
      </template>
    </div>
    <nav class="p-nav" :aria-label="tr('文件操作')" v-if="!selection.length">
      <button :disabled="frozen" @click="act('upload')"><ArrowUpFromLine />{{ tr('上传') }}</button>
      <button :disabled="frozen" @click="mode = 'new'"><Plus />{{ tr('新建') }}</button>
      <button :disabled="frozen" @click="act('refresh')"><RefreshCw />{{ tr('刷新') }}</button>
      <button :disabled="frozen" @click="mode = 'more'"><Ellipsis />{{ tr('更多') }}</button>
    </nav>
    <nav class="p-nav" :aria-label="tr('选中项操作')" v-else>
      <button @click="selected = []"><X />{{ countLabel('项', selection.length) }}</button>
      <button v-if="one?.regular" :disabled="frozen" @click="act('download')">
        <ArrowDownToLine />{{ tr('下载') }}
      </button>
      <button v-if="one?.dir" @click="act('open')"><FolderOpen />{{ tr('打开') }}</button>
      <button @click="act('copy')"><Link2 />{{ tr('复制路径') }}</button>
      <button @click="mode = 'files'"><Ellipsis />{{ tr('更多') }}</button>
    </nav>
    <PhoneSheet
      v-if="mode === 'files' && selection.length"
      :title="one?.name || countLabel('项', selection.length)"
      :detail="one ? details(one) : path"
      @close="cancelSelection"
    >
      <button v-if="one?.dir" @click="act('open')"><FolderOpen />{{ tr('打开') }}</button>
      <button v-if="one?.regular" @click="act('download')"><ArrowDownToLine />{{ tr('保存到设备…') }}</button>
      <button v-if="one?.regular" @click="act('editor')"><Pencil />{{ tr('编辑文件') }}</button>
      <button @click="act('copy')"><Link2 />{{ tr('复制远程路径') }}</button>
      <button v-if="one && usable" @click="act('rename')"><Pencil />{{ tr('重命名') }}</button>
      <button v-if="usable" @click="act('duplicate')"><Files />{{ tr('复制到…') }}</button>
      <button v-if="usable" @click="act('move')"><FolderInput />{{ tr('移动到…') }}</button>
      <button v-if="one" @click="act('details')"><Info />{{ tr('文件属性') }}</button>
      <button v-if="one && usable" @click="act('chmod')"><ShieldCheck />{{ tr('修改权限') }}</button>
      <button class="p-danger" v-if="usable" @click="act('remove')"><Trash2 />{{ tr('删除…') }}</button>
    </PhoneSheet>
    <PhoneSheet v-else-if="mode === 'new'" :title="tr('新建')" :detail="path" @close="mode = ''">
      <button @click="act('mkdir')"><FolderPlus />{{ tr('新建文件夹') }}</button>
      <button @click="act('create')"><FilePlus />{{ tr('新建文件') }}</button>
    </PhoneSheet>
    <PhoneSheet v-else-if="mode === 'more'" :title="tr('当前目录')" :detail="path" @close="mode = ''">
      <button @click="viewPlaces"><FolderOpen />{{ tr('转到路径…') }}</button>
      <button v-if="!temporary" @click="act('bookmark')"><Star />{{ tr('收藏此目录') }}</button>
      <button @click="act('current')"><Copy />{{ tr('复制当前路径') }}</button>
      <button @click="act('hidden')"><Eye />{{ hidden ? tr('不显示隐藏文件') : tr('显示隐藏文件') }}</button>
      <button @click="act('search')"><Search />{{ tr('搜索子目录') }}</button>
      <button @click="act('details')"><Info />{{ tr('当前目录属性') }}</button>
    </PhoneSheet>
    <PhoneSheet v-else-if="mode === 'places'" :title="tr('选择远程目录')" :detail="path" @close="mode = ''">
      <form class="p-query" @submit.prevent="navigate(pathDraft)">
        <input
          v-model="pathDraft"
          :aria-label="tr('远程路径')"
          spellcheck="false"
          autocapitalize="off"
          autocorrect="off"
        />
        <button type="submit" class="p-ico" :aria-label="tr('转到路径…')"><ChevronRight /></button>
      </form>
      <button v-for="p in places" :key="p" @click="navigate(p)">
        <Clock /><span>{{ p }}</span>
      </button>
    </PhoneSheet>
  </section>
</template>
