<script setup lang="ts">
import { behavior, fontFamily } from './settings'
import { tr, message, countLabel, terminalSize } from './i18n'
import { computed, ref, onMounted, onBeforeUnmount, watch, nextTick } from 'vue'
import { terminalScheme } from './terminalThemes'
import { Terminal } from '@xterm/xterm'
import '@xterm/xterm/css/xterm.css'
import {
  logicalLines,
  picks,
  commandMarkers,
  type Integration,
  type TermAction,
  type PickToken,
} from './terminalTools'
import { pathText, type Formats } from './exchange'
import {
  ArrowDownToLine,
  ArrowUpFromLine,
  Columns2,
  MousePointer2,
  Eraser,
  Bell,
  FolderOpen,
} from '@lucide/vue'
import { FitAddon } from '@xterm/addon-fit'
import { SearchAddon } from '@xterm/addon-search'
import { Channel, invoke } from '@tauri-apps/api/core'
import { ArrowUp, ArrowDown, ClipboardPaste, Copy, Search, X, Terminal as TerminalIcon } from '@lucide/vue'
import {
  ContextMenuRoot,
  ContextMenuTrigger,
  ContextMenuPortal,
  ContextMenuContent,
  ContextMenuItem,
  DialogRoot,
  DialogPortal,
  DialogOverlay,
  DialogContent,
  DialogTitle,
  DialogDescription,
  DialogClose,
} from 'reka-ui'
import { shortcut, confirmPaste, preview, inputQueue, decodeFrame, touchInput } from './terminal'
const props = defineProps<{
  id: string
  tab: string
  visible: boolean
  nativeExchange?: boolean
  android?: boolean
  commandAlert?: boolean
  passive?: boolean
  address: string
  name: string
  dark?: boolean
  schemeId?: string
  blocked: boolean
}>()
const emit = defineEmits<{
  request: [action: TermAction, value?: string]
  integration: [state: Integration]
  directory: [uri: string]
  ended: [message: string]
  locate: [path: string]
  notice: [message: string]
  ready: []
}>()
const el = ref<HTMLDivElement>()
const scheme = computed(() => terminalScheme(props.schemeId, props.dark ?? true))
const term = new Terminal({
  // Required by addon-search for highlight decorations.
  allowProposedApi: true,
  fontFamily: fontFamily.value,
  fontSize: terminalSize.value,
  lineHeight: behavior.lineHeight / 100,
  cursorStyle: behavior.cursor,
  cursorBlink: behavior.blink,
  scrollback: behavior.scrollback,
  scrollOnUserInput: behavior.scrollOnInput,
  theme: scheme.value.colors,
  minimumContrastRatio: 4.5,
})
watch([terminalSize, fontFamily, () => behavior.lineHeight], ([size, font, height]) => {
  term.options.fontSize = size
  term.options.fontFamily = font
  term.options.lineHeight = height / 100
  cancelAnimationFrame(frame)
  frame = requestAnimationFrame(resize)
})
watch(
  () => behavior.cursor,
  (value) => {
    term.options.cursorStyle = value
  },
)
watch(
  () => behavior.blink,
  (value) => {
    term.options.cursorBlink = value && !ended
  },
)
watch(
  () => behavior.scrollback,
  (value) => {
    term.options.scrollback = value
  },
)
watch(
  () => behavior.scrollOnInput,
  (value) => {
    term.options.scrollOnUserInput = value
  },
)
watch(scheme, (next, previous) => {
  term.options.theme = next.colors
  if (next.dark !== previous.dark && query.value) find(false, true)
})
const fit = new FitAddon()
const search = new SearchAddon()
const target = { id: props.id, tab: props.tab }
const ready = ref(false),
  selected = ref(false),
  dimensions = ref('')
const searching = ref(false),
  query = ref(''),
  results = ref(''),
  field = ref<HTMLInputElement>()
const pending = ref('')
let live = true,
  ended = false,
  expected = 1,
  frame = 0,
  clipboardRequest = 0
const queue = inputQueue(
  (seq, action) => invoke<void>('input', { ...target, seq, action }),
  (e) => end(String(e)),
)
const modifier = ref('')
function sendTouch(key: string) {
  if (!ready.value || !props.visible || props.passive || props.blocked || pending.value) return
  if (key === 'Ctrl' || key === 'Alt') modifier.value = modifier.value === key ? '' : key
  else {
    queue.send({ text: touchInput(key, modifier.value, term.modes.applicationCursorKeysMode) })
    modifier.value = ''
  }
  focus()
}
function end(message: string) {
  if (!live || ended) return
  ended = true
  ready.value = false
  queue.close()
  pending.value = ''
  term.options.disableStdin = true
  term.options.cursorBlink = false
  emit('ended', message)
  void invoke('close_terminal', target).catch(() => {})
}
function focus() {
  if (live && props.visible && !props.passive && !props.blocked && !pending.value && !quick.value.length)
    term.focus()
}
function resize() {
  if (!live || !props.visible || !el.value?.clientWidth || !el.value.clientHeight) return
  fit.fit()
  dimensions.value = term.cols + ' × ' + term.rows
}
const observer = new ResizeObserver(() => {
  cancelAnimationFrame(frame)
  frame = requestAnimationFrame(resize)
})
const channel = new Channel<ArrayBuffer>()
channel.onmessage = (raw) => {
  if (!live || ended) return
  try {
    const seq = expected++
    const data = decodeFrame(raw, seq)
    if (!data.length) return end('远程终端已关闭')
    term.write(data, () => {
      if (live && !ended) void invoke('ack', { ...target, seq }).catch(() => end('终端连接已关闭'))
    })
  } catch (e) {
    end(String(e))
  }
}
function find(back = false, incremental = false) {
  if (!query.value) {
    search.clearDecorations()
    term.clearSelection()
    results.value = ''
    return
  }
  const options = {
    incremental,
    decorations: {
      matchBackground: scheme.value.dark ? '#63512b' : '#fff0b8',
      matchOverviewRuler: '#c3974d',
      activeMatchBackground: scheme.value.dark ? '#6652c9' : '#f9d477',
      activeMatchBorder: '#bd892c',
      activeMatchColorOverviewRuler: '#b07c16',
    },
  }
  if (!(back ? search.findPrevious(query.value, options) : search.findNext(query.value, options)))
    results.value = '无匹配'
}
function showSearch() {
  searching.value = true
  nextTick(() => {
    field.value?.focus()
    field.value?.select()
  })
}
function hideSearch() {
  searching.value = false
  search.clearDecorations()
  term.clearSelection()
  query.value = ''
  focus()
}
watch(query, () => {
  if (searching.value) find(false, true)
})
async function copy() {
  const selection = term.getSelection()
  if (!selection) return emit('notice', '请先选中终端文字')
  try {
    await navigator.clipboard.writeText(selection)
    if (live && props.visible) emit('notice', '已复制')
  } catch {
    emit('notice', '无法写入剪贴板，请检查剪贴板权限')
  }
  focus()
}
function paste(text: string) {
  if (!live || !props.visible || props.passive || props.blocked || !ready.value || !text || pending.value)
    return
  if (text.length > 1024 * 1024) return emit('notice', '粘贴内容过长，请分段粘贴或使用文件传输')
  if (confirmPaste(text)) pending.value = text
  else {
    term.paste(text)
    focus()
  }
}
function accept() {
  const text = pending.value
  pending.value = ''
  if (live && props.visible && ready.value && !props.blocked && text) term.paste(text)
}
const quick = ref<PickToken[]>([]),
  quickIndex = ref(0),
  quickFilter = ref(''),
  picker = ref<HTMLElement>()
const integrated = ref(false),
  running = ref(false),
  filePaste = ref(false),
  selectedPath = ref('')
const markers = commandMarkers(term, (state) => {
  integrated.value = state.available
  running.value = state.running
  emit('integration', state)
})
function rescan() {
  const buf = term.buffer.active
  quick.value = picks(logicalLines(buf, buf.viewportY, buf.viewportY + term.rows - 1))
  quickIndex.value = 0
  quickFilter.value = ''
}
function exitPick() {
  quick.value = []
  nextTick(focus)
}
function startPick() {
  if (term.buffer.active.type !== 'normal') return emit('notice', '不支持在全屏程序中快速选取')
  if (searching.value) hideSearch()
  rescan()
  if (!quick.value.length) return emit('notice', '未找到可选取的路径、网址或提交编号')
  term.blur()
  nextTick(() => picker.value?.focus())
}
async function copyValue(value: string) {
  try {
    await navigator.clipboard.writeText(value)
    if (live && props.visible) emit('notice', '已复制')
  } catch {
    emit('notice', '无法访问剪贴板')
  }
}
function chooseToken(token: PickToken, mode: 'copy' | 'download' | 'locate' = 'copy') {
  if (!token || !props.visible || props.blocked) return
  exitPick()
  if (mode === 'copy') void copyValue(token.value)
  else emit('request', mode, token.value)
}
function pickKey(event: KeyboardEvent) {
  if (event.isComposing || event.keyCode === 229 || event.key === 'Tab') return
  event.preventDefault()
  if (event.key === 'Escape') return exitPick()
  if (event.key === 'Enter') return chooseToken(quick.value[quickIndex.value])
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    quickIndex.value =
      (quickIndex.value + (event.key === 'ArrowUp' ? -1 : 1) + quick.value.length) % quick.value.length
    nextTick(() => picker.value?.querySelector('[aria-current=true]')?.scrollIntoView({ block: 'nearest' }))
  } else if (!event.ctrlKey && !event.metaKey && !event.altKey && /^[a-z]$/i.test(event.key)) {
    const prefix = quickFilter.value + event.key.toLowerCase()
    const item = quick.value.find((x) => x.key === prefix)
    if (item) return chooseToken(item)
    quickFilter.value = quick.value.some((x) => x.key.startsWith(prefix)) ? prefix : ''
  } else quickFilter.value = ''
}
function action(type: TermAction) {
  if (!live || !ready.value || props.blocked || props.passive || !props.visible) return
  switch (type) {
    case 'quick':
      startPick()
      break
    case 'clear':
      term.clear()
      focus()
      break
    case 'search':
      showSearch()
      break
    case 'next':
    case 'previous':
      if (!markers.jump(type === 'next' ? 1 : -1)) emit('notice', '输出不完整或已滚出缓冲区')
      break
    case 'output': {
      const value = markers.output()
      if (!value) emit('notice', '输出不完整或已滚出缓冲区')
      else void copyValue(value)
      break
    }
    case 'download':
    case 'locate':
      emit('request', type, selectedPath.value)
      break
    default:
      emit('request', type)
  }
}
defineExpose({ focus, paste, action })
async function refreshTypes(open: boolean) {
  filePaste.value = false
  if (!open || !props.nativeExchange) return
  try {
    const f = await invoke<Formats>('paste_formats')
    filePaste.value = f.files || f.image || f.remote
  } catch {
    /* reading on explicit paste reports an unavailable clipboard */
  }
}
async function readClipboard() {
  if (props.nativeExchange) {
    emit('request', 'paste')
    return
  }
  const request = ++clipboardRequest
  try {
    const text = await navigator.clipboard.readText()
    if (request === clipboardRequest) paste(text)
  } catch {
    emit('notice', '无法读取剪贴板，可尝试 Shift+Insert')
  }
}
function rightClick(event: MouseEvent) {
  if (
    props.android ||
    !behavior.rightPaste ||
    event.shiftKey ||
    event.button !== 2 ||
    term.modes.mouseTrackingMode !== 'none' ||
    !ready.value ||
    props.blocked ||
    props.passive ||
    !props.visible
  )
    return
  event.preventDefault()
  event.stopImmediatePropagation()
  void readClipboard()
}
let selecting = false
function startSelection(event: PointerEvent) {
  selecting = event.button === 0 && behavior.copySelection && !props.android
}
function endSelection(event: PointerEvent) {
  const copyNow = selecting && event.button === 0
  selecting = false
  if (copyNow && props.visible && !props.blocked && !props.passive && term.hasSelection()) void copy()
}
const touchKeys = computed(() => {
  const main = ['Esc', 'Tab', 'Ctrl', 'Alt', '←', '↑', '↓', '→']
  const symbols = ['/', '-', '|', '~', '_', '&', ':']
  return behavior.touchKeys === 'basic'
    ? main
    : behavior.touchKeys === 'symbols'
      ? [...symbols, ...main]
      : [...main, ...symbols]
})
watch(
  () => behavior.touchKeys,
  () => {
    modifier.value = ''
  },
)
const shortcutLabel = (value: string) =>
  navigator.platform.startsWith('Mac') ? value.replace('Ctrl+Shift+', '⌘') : value
function onPaste(e: ClipboardEvent) {
  e.preventDefault()
  e.stopPropagation()
  // Middle-button PRIMARY selection is text only on Linux.
  if (
    props.nativeExchange &&
    (e.clipboardData?.files.length ||
      e.clipboardData?.types.some((t) => t === 'text/uri-list' || t === 'Files'))
  ) {
    emit('request', 'paste')
    return
  }
  paste(e.clipboardData?.getData('text/plain') ?? '')
}
onMounted(async () => {
  term.loadAddon(fit)
  term.loadAddon(search)
  term.parser.registerOscHandler(7, (uri) => {
    emit('directory', uri)
    return true
  })
  term.parser.registerOscHandler(133, markers.osc)
  term.open(el.value!)
  term.onScroll(() => {
    if (quick.value.length) {
      rescan()
      if (!quick.value.length) exitPick()
    }
  })
  term.buffer.onBufferChange(() => {
    if (quick.value.length) exitPick()
  })
  observer.observe(el.value!)
  resize()
  term.onSelectionChange(() => {
    selected.value = term.hasSelection()
    const s = selected.value ? pathText(term.getSelection()) : ''
    selectedPath.value = s && (s.includes('/') || /\.[\p{L}\p{N}]{1,15}$/u.test(s)) ? s : ''
  })
  search.onDidChangeResults(({ resultIndex, resultCount }) => {
    results.value = resultCount ? resultIndex + 1 + ' / ' + resultCount : '无匹配'
  })
  term.attachCustomKeyEventHandler((e) => {
    const action = shortcut(e)
    if (!action) return true
    e.preventDefault()
    if (e.type === 'keydown' && !e.repeat) {
      if (action === 'copy') void copy()
      else if (action === 'paste') void readClipboard()
      else showSearch()
    }
    return false
  })
  term.onData((text) => {
    if (props.android && modifier.value && text.length === 1) {
      text = touchInput(text, modifier.value)
      modifier.value = ''
    }
    if (ready.value) queue.send({ text })
  })
  term.onResize(({ cols, rows }) => {
    if (quick.value.length) rescan()
    if (ready.value) queue.send({ size: [cols, rows] })
  })
  const cols = term.cols,
    rows = term.rows
  try {
    await invoke('terminal', { ...target, cols, rows, output: channel })
    if (!live || ended) {
      await invoke('close_terminal', target)
      return
    }
    resize()
    ready.value = true
    if (cols !== term.cols || rows !== term.rows) queue.send({ size: [term.cols, term.rows] })
    emit('ready')
    focus()
  } catch (e) {
    end(String(e))
  }
})
watch(
  () => [props.visible, props.blocked, props.passive],
  () => {
    if (!props.visible || props.blocked || props.passive) {
      modifier.value = ''
      clipboardRequest++
      pending.value = ''
      quick.value = []
      term.blur()
    } else
      nextTick(() => {
        resize()
        if (searching.value) field.value?.focus()
        else focus()
      })
  },
)
onBeforeUnmount(() => {
  live = false
  clipboardRequest++
  queue.close()
  observer.disconnect()
  cancelAnimationFrame(frame)
  term.dispose()
  void invoke('close_terminal', target).catch(() => {})
})
</script>
<template>
  <div class="ks-address" v-if="!android">
    <TerminalIcon /><span :title="address">{{ address }}</span>
    <div class="pty-tools">
      <small>{{ dimensions }}</small>
      <button
        class="ico"
        :aria-label="tr('复制选区')"
        :title="shortcutLabel(tr('复制选区  Ctrl+Shift+C'))"
        :disabled="!selected"
        @click="copy"
      >
        <Copy />
      </button>
      <button
        class="ico"
        :aria-label="tr('粘贴')"
        :title="shortcutLabel(tr('粘贴  Ctrl+Shift+V'))"
        :disabled="!ready"
        @click="readClipboard"
      >
        <ClipboardPaste />
      </button>
      <button
        class="ico"
        :aria-label="tr('搜索终端')"
        :title="shortcutLabel(tr('搜索终端  Ctrl+Shift+F'))"
        :aria-pressed="searching"
        @click="searching ? hideSearch() : showSearch()"
      >
        <Search />
      </button>
      <slot name="scheme" />
    </div>
    <slot />
  </div>
  <div class="pty-body">
    <ContextMenuRoot :modal="false" @update:open="refreshTypes">
      <ContextMenuTrigger as-child>
        <div
          ref="el"
          class="ks-console ks-pty"
          :style="{ backgroundColor: scheme.colors.background, color: scheme.colors.foreground }"
          @paste.capture="onPaste"
          @contextmenu.capture="rightClick"
          @pointerdown.capture="startSelection"
          @pointerup="endSelection"
          @pointercancel="selecting = false"
          @keydown.stop
          @drop.prevent
        ></div>
      </ContextMenuTrigger>
      <ContextMenuPortal>
        <ContextMenuContent class="ks-pop" :collision-padding="10" @close-auto-focus.prevent="focus">
          <ContextMenuItem :disabled="!selected" @select="copy"><Copy />{{ tr('复制选区') }}</ContextMenuItem>
          <ContextMenuItem :disabled="!ready" @select="readClipboard"
            ><ClipboardPaste />{{ filePaste ? tr('粘贴文件…') : tr('粘贴') }}</ContextMenuItem
          >
          <ContextMenuItem v-if="selectedPath" @select="action('locate')"
            ><FolderOpen />{{ tr('在文件中显示') }}</ContextMenuItem
          >
          <ContextMenuItem v-if="selectedPath" @select="action('download')"
            ><ArrowDownToLine />{{ tr('下载到…') }}</ContextMenuItem
          >
          <ContextMenuItem :disabled="!ready" @select="action('upload')"
            ><ArrowUpFromLine />{{ tr('上传到当前目录…') }}</ContextMenuItem
          >
          <ContextMenuItem @select="showSearch"><Search />{{ tr('搜索终端') }}</ContextMenuItem>
          <ContextMenuItem @select="startPick"><MousePointer2 />{{ tr('快速选取') }}</ContextMenuItem>
          <ContextMenuItem v-if="integrated" @select="action('output')"
            ><Copy />{{ tr('复制本段输出') }}</ContextMenuItem
          >
          <ContextMenuItem v-if="running" @select="action('alert')"
            ><Bell />{{ commandAlert ? tr('取消命令提醒') : tr('命令结束时提醒我') }}</ContextMenuItem
          >
          <ContextMenuItem :disabled="!ready" @select="action('split')"
            ><Columns2 />{{ tr('并排打开新终端') }}</ContextMenuItem
          >
          <ContextMenuItem @select="action('clear')"><Eraser />{{ tr('清屏') }}</ContextMenuItem>
        </ContextMenuContent>
      </ContextMenuPortal>
    </ContextMenuRoot>
    <section
      v-if="quick.length"
      ref="picker"
      tabindex="-1"
      class="quick-pick"
      :aria-label="tr('快速选取')"
      @keydown.stop="pickKey"
      @keyup.stop
      @focusout="!picker?.contains($event.relatedTarget as Node) && (quick = [])"
    >
      <header>
        <MousePointer2 />{{ tr('快速选取') }}<small>{{ tr('输入标签复制') }}</small
        ><button class="ico" :aria-label="tr('关闭')" @click="exitPick"><X /></button>
      </header>
      <div
        v-for="(token, i) in quick"
        :key="token.key"
        :aria-current="quickIndex === i"
        :class="{ dim: !token.key.startsWith(quickFilter) }"
      >
        <button :title="token.value" @click="chooseToken(token)">
          <kbd>{{ token.key.toUpperCase() }}</kbd><span>{{ token.value }}</span>
        </button>
        <template v-if="token.path">
          <button
            class="ico"
            :aria-label="tr('定位')"
            :title="tr('定位')"
            @click="chooseToken(token, 'locate')"
          >
            <FolderOpen />
          </button>
          <button
            class="ico"
            :aria-label="tr('下载到…')"
            :title="tr('下载到…')"
            @click="chooseToken(token, 'download')"
          >
            <ArrowDownToLine />
          </button>
        </template>
      </div>
    </section>
    <div
      v-if="searching"
      class="pty-find"
      role="search"
      @keydown.stop
      @keydown.esc="!$event.isComposing && hideSearch()"
    >
      <Search />
      <input
        ref="field"
        v-model="query"
        :aria-label="tr('查找终端文本')"
        :placeholder="tr('查找终端文本')"
        maxlength="512"
        @keydown.enter="!$event.isComposing && find($event.shiftKey)"
      />
      <small aria-live="polite">{{ query ? message(results) : '' }}</small>
      <button class="ico" :aria-label="tr('上一处')" :disabled="!query" @click="find(true)">
        <ArrowUp />
      </button>
      <button class="ico" :aria-label="tr('下一处')" :disabled="!query" @click="find()"><ArrowDown /></button>
      <button class="ico" :aria-label="tr('关闭搜索')" @click="hideSearch"><X /></button>
    </div>
  </div>
  <div
    v-if="android && !passive && behavior.touchKeys !== 'off'"
    class="touch-strip"
    :aria-label="tr('终端按键')"
    role="group"
  >
    <button
      :aria-label="selected ? tr('复制选区') : tr('粘贴')"
      @pointerdown.prevent
      @click="selected ? copy() : readClipboard()"
    >
      <component :is="selected ? Copy : ClipboardPaste" />
    </button>
    <button
      type="button"
      v-for="key in touchKeys"
      :key="key"
      :disabled="!ready || !!blocked || !!pending"
      :aria-pressed="key === 'Ctrl' || key === 'Alt' ? modifier === key : undefined"
      @pointerdown.prevent
      @click="sendTouch(key)"
    >
      {{ key }}
    </button>
  </div>
  <DialogRoot :open="!!pending" @update:open="!$event && (pending = '')">
    <DialogPortal>
      <DialogOverlay class="ks-overlay" />
      <DialogContent class="ks-modal" @close-auto-focus.prevent="focus">
        <div class="ks-modal-head">
          <DialogTitle>{{ tr('粘贴到 {0}？', name) }}</DialogTitle>
        </div>
        <DialogDescription>{{ tr('粘贴内容包含换行或控制字符，命令可能会立即执行。') }}</DialogDescription>
        <p>
          {{ address }} · {{ countLabel('字符', pending.length)
          }}{{ pending.length > 1500 ? tr('（仅显示前 1500 个字符）') : '' }}
        </p>
        <pre class="pty-preview" dir="ltr">{{ preview(pending) }}</pre>
        <div class="pty-confirm">
          <DialogClose class="ks-btn">{{ tr('取消') }}</DialogClose>
          <button class="ks-btn main" @click="accept">{{ tr('确认粘贴') }}</button>
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
<style scoped>
.quick-pick {
  position: absolute;
  z-index: 5;
  inset: 8px 12px auto auto;
  width: min(560px, calc(100% - 24px));
  max-height: calc(100% - 16px);
  overflow: auto;
  outline: 0;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--surface, var(--paper));
  color: var(--ink);
  box-shadow: var(--shadow);
  padding: 5px;
  font-size: var(--small);
}
.quick-pick div,
.quick-pick header,
.quick-pick button:first-child {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}
.quick-pick header {
  padding: 4px 7px;
}
.quick-pick header small {
  color: var(--sub);
  flex: 1;
}
.quick-pick div {
  padding: 1px 6px;
  border-radius: 4px;
}
.quick-pick div[aria-current='true'],
.quick-pick div:hover {
  background: var(--wash);
}
.quick-pick button:first-child {
  height: 34px;
  flex: 1;
  font-family: var(--mono);
}
.quick-pick kbd {
  font: 600 var(--small) var(--mono);
  color: var(--accent);
  min-width: 24px;
}
.quick-pick span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.quick-pick .dim {
  opacity: 0.45;
}
</style>
