<script setup lang="ts">
import { tr, message, countLabel, terminalSize } from './i18n'
import { computed, ref, onMounted, onBeforeUnmount, watch, nextTick } from 'vue'
import { terminalScheme } from './terminalThemes'
import { Terminal } from '@xterm/xterm'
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
import { shortcut, confirmPaste, preview, inputQueue, decodeFrame } from './terminal'
const props = defineProps<{
  id: string
  tab: string
  visible: boolean
  passive?: boolean
  address: string
  name: string
  dark?: boolean
  schemeId?: string
  blocked: boolean
}>()
const emit = defineEmits<{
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
  fontFamily: '"Cascadia Mono",Consolas,Menlo,monospace',
  fontSize: terminalSize.value,
  lineHeight: 1.14,
  cursorBlink: true,
  scrollback: 10000,
  theme: scheme.value.colors,
  minimumContrastRatio: 4.5,
})
watch(terminalSize, (size) => {
  term.options.fontSize = size
  cancelAnimationFrame(frame)
  frame = requestAnimationFrame(resize)
})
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
  if (live && props.visible && !props.passive && !props.blocked && !pending.value) term.focus()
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
async function readClipboard() {
  const request = ++clipboardRequest
  try {
    const text = await navigator.clipboard.readText()
    if (request === clipboardRequest) paste(text)
  } catch {
    emit('notice', '无法读取剪贴板，可尝试 Shift+Insert')
  }
}
function onPaste(e: ClipboardEvent) {
  e.preventDefault()
  e.stopPropagation()
  paste(e.clipboardData?.getData('text/plain') ?? '')
}
onMounted(async () => {
  term.loadAddon(fit)
  term.loadAddon(search)
  term.parser.registerOscHandler(7, (uri) => {
    emit('directory', uri)
    return true
  })
  term.open(el.value!)
  observer.observe(el.value!)
  resize()
  term.onSelectionChange(() => (selected.value = term.hasSelection()))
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
    if (ready.value) queue.send({ text })
  })
  term.onResize(({ cols, rows }) => {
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
      clipboardRequest++
      pending.value = ''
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
  <div class="ks-address">
    <TerminalIcon /><span :title="address">{{ address }}</span>
    <div class="pty-tools">
      <small>{{ dimensions }}</small>
      <button
        class="ico"
        :aria-label="tr('复制选区')"
        :title="tr('复制选区  Ctrl+Shift+C')"
        :disabled="!selected"
        @click="copy"
      >
        <Copy />
      </button>
      <button
        class="ico"
        :aria-label="tr('粘贴')"
        :title="tr('粘贴  Ctrl+Shift+V')"
        :disabled="!ready"
        @click="readClipboard"
      >
        <ClipboardPaste />
      </button>
      <button
        class="ico"
        :aria-label="tr('搜索终端')"
        :title="tr('搜索终端  Ctrl+Shift+F')"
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
    <ContextMenuRoot :modal="false">
      <ContextMenuTrigger as-child>
        <div
          ref="el"
          class="ks-console ks-pty"
          :style="{ backgroundColor: scheme.colors.background, color: scheme.colors.foreground }"
          @paste.capture="onPaste"
          @keydown.stop
          @drop.prevent
        ></div>
      </ContextMenuTrigger>
      <ContextMenuPortal>
        <ContextMenuContent class="ks-pop" :collision-padding="10" @close-auto-focus.prevent>
          <ContextMenuItem :disabled="!selected" @select="copy"><Copy />{{ tr('复制选区') }}</ContextMenuItem>
          <ContextMenuItem :disabled="!ready" @select="readClipboard"
            ><ClipboardPaste />{{ tr('粘贴') }}</ContextMenuItem
          >
          <ContextMenuItem v-if="selected" @select="emit('locate', term.getSelection())"
            ><Search />{{ tr('在文件管理器中显示') }}</ContextMenuItem
          >
          <ContextMenuItem @select="showSearch"><Search />{{ tr('搜索终端') }}</ContextMenuItem>
        </ContextMenuContent>
      </ContextMenuPortal>
    </ContextMenuRoot>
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
