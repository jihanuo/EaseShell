<script setup lang="ts">
import { computed, nextTick, onMounted, onBeforeUnmount, ref, watch } from 'vue'
import { DialogRoot, DialogContent, DialogOverlay, DialogPortal, DialogTitle } from 'reka-ui'
import { FilePenLine, Search, X, ArrowUp, ArrowDown, Copy, RotateCcw } from '@lucide/vue'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { behavior } from './settings'
import { tr, message } from './i18n'
const props = defineProps<{ id: string; path: string; host: string; draftScope?: string }>()
const emit = defineEmits<{ close: []; refresh: [] }>()
type Doc = { text: string; encoding: string; eol: string; revision: string }
const original = ref<Doc>(),
  draft = ref<Doc>(),
  area = ref<HTMLTextAreaElement>(),
  field = ref<HTMLInputElement>()
const busy = ref(''),
  error = ref(''),
  status = ref(''),
  confirm = ref(''),
  find = ref(false),
  query = ref(''),
  replacement = ref(''),
  matchCase = ref(behavior.matchCase)
const cursor = ref(0)
const position = computed(() => {
  const prefix = draft.value?.text.slice(0, cursor.value) || ''
  return [prefix.split('\n').length, prefix.length - prefix.lastIndexOf('\n')]
})
const dirty = computed(
  () =>
    !!draft.value &&
    (original.value?.text !== draft.value.text ||
      original.value.revision !== draft.value.revision ||
      original.value.encoding !== draft.value.encoding ||
      original.value.eol !== draft.value.eol),
)
const target = { id: props.id, path: props.path }
const draftKey = props.draftScope
  ? 'ease:editor-draft:v1:' + JSON.stringify([props.draftScope, props.path])
  : ''
const recoverable = ref<Doc>()
const remoteVersion = ref<Doc>()
const comparing = ref(false)
const keepDraft = ref(false)
let lastWrite: string | null = null

function loadDraft() {
  if (!draftKey) return
  try {
    lastWrite = localStorage.getItem(draftKey)
    const value = JSON.parse(lastWrite ?? 'null')
    if (value && ['text', 'encoding', 'eol', 'revision'].every((k) => typeof value[k] === 'string'))
      recoverable.value = value
  } catch {
    // Remote editing remains available when local storage is unavailable.
  }
}
function storeDraft() {
  if (!draftKey) return
  try {
    if (localStorage.getItem(draftKey) !== lastWrite) {
      keepDraft.value = false
      status.value = tr('另一窗口已更新本机草稿')
      return
    }
    if (!dirty.value || !draft.value) {
      localStorage.removeItem(draftKey)
      lastWrite = null
      recoverable.value = undefined
    } else {
      const next = JSON.stringify(draft.value)
      localStorage.setItem(draftKey, next)
      lastWrite = next
    }
  } catch {
    keepDraft.value = false
    status.value = tr('无法保存本机草稿')
  }
}
function restoreDraft() {
  if (!recoverable.value || !original.value) return
  draft.value = { ...recoverable.value }
  recoverable.value = undefined
  keepDraft.value = true
}
function forgetDraft() {
  try {
    if (localStorage.getItem(draftKey) === lastWrite) localStorage.removeItem(draftKey)
    lastWrite = null
  } catch {
    status.value = tr('无法清除本机草稿')
  }
}
watch(
  draft,
  () => {
    if (keepDraft.value) storeDraft()
  },
  { deep: true, flush: 'post' },
)
let off: (() => void) | undefined
let guard = Promise.resolve()
function protect(value: boolean) {
  guard = guard
    .then(() => invoke<void>('editor_dirty', { dirty: value }))
    .catch((e) => {
      error.value = String(e)
    })
}
watch(dirty, protect, { flush: 'sync' })
onMounted(async () => {
  if (isTauri()) off = await listen('editor-close', () => request('close'))
  await read()
  loadDraft()
})
onBeforeUnmount(() => off?.())
async function read(hint = 'auto') {
  busy.value = tr('正在读取文件…')
  remoteVersion.value = undefined
  error.value = status.value = confirm.value = ''
  try {
    const data = await invoke<Doc>('read_document', { ...target, hint })
    if (original.value && original.value.revision !== data.revision) emit('refresh')
    original.value = data
    draft.value = { ...data }
    cursor.value = 0
    find.value = false
    await nextTick()
    area.value?.focus()
  } catch (e) {
    error.value = String(e)
  } finally {
    busy.value = ''
  }
}
async function save() {
  if (!dirty.value || !draft.value || busy.value || confirm.value) return
  busy.value = tr('正在保存…')
  error.value = status.value = ''
  remoteVersion.value = undefined
  try {
    const revision = await invoke<string>('save_document', { ...target, document: { ...draft.value } })
    draft.value.revision = revision
    original.value = { ...draft.value }
    status.value = tr('已保存')
    emit('refresh')
  } catch (e) {
    error.value = String(e)
    // A rejected save can mean the directory snapshot is stale. Refresh
    // both panes without replacing the draft or its original revision.
    if (error.value === '远端文件已更改，未覆盖') emit('refresh')
  } finally {
    busy.value = ''
  }
}
async function compareRemote() {
  if (comparing.value) return
  if (remoteVersion.value) {
    remoteVersion.value = undefined
    return
  }
  comparing.value = true
  try {
    remoteVersion.value = await invoke<Doc>('read_document', { ...target, hint: 'auto' })
  } catch (e) {
    status.value = message(String(e))
  } finally {
    comparing.value = false
  }
}
async function request(kind: string, approved = false) {
  if (busy.value) return
  if (!approved && dirty.value) {
    confirm.value = kind
    return
  }
  if (kind === 'close') {
    if (dirty.value && keepDraft.value) forgetDraft()
    if (dirty.value) protect(false)
    await guard
    emit('close')
  } else await read(kind)
}
async function copy() {
  try {
    await navigator.clipboard.writeText(draft.value!.text)
    status.value = tr('已复制全文')
  } catch (e) {
    error.value = String(e)
  }
}
const matches = computed(() => {
  if (!query.value || !draft.value) return []
  const pattern = new RegExp(query.value.replace(/[.*+?^$(){}|[\]\\]/g, '\\$&'), matchCase.value ? 'g' : 'gi')
  const hits: number[] = []
  let m
  while ((m = pattern.exec(draft.value.text))) hits.push(m.index)
  return hits
})
const index = ref(-1)
watch(matches, () => {
  index.value = -1
})
function selectHit(i: number) {
  const el = area.value,
    n = matches.value.length
  if (!el || !n) return
  index.value = (i + n) % n
  const start = matches.value[index.value]
  el.focus()
  el.setSelectionRange(start, start + query.value.length)
  const lines = el.value.slice(0, start).split('\n').length - 1
  el.scrollTop = Math.max(0, lines * parseFloat(getComputedStyle(el).lineHeight) - el.clientHeight / 2)
}
function step(by = 1) {
  selectHit(index.value < 0 ? (by === 1 ? 0 : -1) : index.value + by)
}
async function replace(all = false) {
  const doc = draft.value,
    el = area.value,
    hits = matches.value
  if (!doc || !el || !hits.length || busy.value || confirm.value) return
  const size = query.value.length
  if (doc.text.length + (replacement.value.length - size) * (all ? hits.length : 1) > 4194304) {
    error.value = tr('替换结果过大')
    return
  }
  let begin = hits[Math.max(0, index.value)]
  if (!all && el.selectionEnd - el.selectionStart === size && hits.includes(el.selectionStart))
    begin = el.selectionStart
  let end = begin + size,
    insert = replacement.value
  if (all) {
    const parts: string[] = []
    let last = 0
    for (const i of hits) {
      parts.push(doc.text.slice(last, i))
      last = i + size
    }
    parts.push(doc.text.slice(last))
    begin = 0
    end = doc.text.length
    insert = parts.join(replacement.value)
  }
  el.focus()
  el.setSelectionRange(begin, end)
  // Keep replacements on the native undo stack where supported.
  if (!document.execCommand('insertText', false, insert)) el.setRangeText(insert, begin, end, 'end')
  doc.text = el.value
  await nextTick()
  if (!all)
    selectHit(
      Math.max(
        0,
        matches.value.findIndex((x) => x >= begin + insert.length),
      ),
    )
}
function search() {
  const el = area.value
  if (el && el.selectionEnd > el.selectionStart) {
    const selection = el.value.slice(el.selectionStart, el.selectionEnd)
    if (selection.length < 512 && !selection.includes('\n')) query.value = selection
  }
  find.value = true
  nextTick(() => field.value?.select())
}
function escape() {
  if (confirm.value) confirm.value = ''
  else if (find.value) {
    find.value = false
    area.value?.focus()
  } else request('close')
}
function key(e: KeyboardEvent) {
  if (e.isComposing) return
  const k = e.key.toLowerCase()
  if ((e.ctrlKey || e.metaKey) && ['s', 'h', 'f'].includes(k)) {
    e.preventDefault()
    if (!confirm.value && draft.value) k === 's' ? save() : search()
  } else if (e.key === 'F3') {
    e.preventDefault()
    step(e.shiftKey ? -1 : 1)
  }
}
function track() {
  cursor.value = area.value?.selectionEnd || 0
}
</script>
<template>
  <DialogRoot open>
    <DialogPortal
      ><DialogOverlay class="ks-overlay" />
      <DialogContent
        class="ks-modal editor"
        :aria-describedby="undefined"
        @escape-key-down.prevent="escape"
        @interact-outside.prevent
        @keydown="key"
      >
        <header>
          <FilePenLine /><DialogTitle :title="host + ' · ' + path">{{ host }} · {{ path }}</DialogTitle>
          <template v-if="draft">
            <button :title="tr('查找和替换') + ' (Ctrl+F)'" :aria-label="tr('查找和替换')" @click="search">
              <Search />
            </button>
            <button :title="tr('复制全文')" @click="copy"><Copy /></button>
            <button :title="tr('重新读取')" @click="request('auto')"><RotateCcw /></button>
            <button
              class="ks-btn main"
              :disabled="!dirty || !!busy || !!confirm"
              title="Ctrl+S"
              @click="save"
            >
              {{ tr('保存') }}
            </button>
          </template>
          <button :title="tr('关闭编辑器')" @click="request('close')"><X /></button>
        </header>
        <section v-if="find" class="find">
          <input
            ref="field"
            v-model="query"
            :aria-label="tr('查找内容')"
            :placeholder="tr('查找内容')"
            @keydown.enter.prevent="step($event.shiftKey ? -1 : 1)"
          />
          <span>{{ index + 1 }} / {{ matches.length }}</span>
          <button
            :aria-label="tr('区分大小写')"
            :title="tr('区分大小写')"
            :aria-pressed="matchCase"
            @click="matchCase = !matchCase"
          >
            Aa
          </button>
          <button :title="tr('上一个匹配')" @click="step(-1)"><ArrowUp /></button>
          <button :title="tr('下一个匹配')" @click="step()"><ArrowDown /></button>
          <input
            v-model="replacement"
            :aria-label="tr('替换为')"
            :placeholder="tr('替换为')"
            @keydown.enter.prevent="replace()"
          />
          <button :disabled="!matches.length || !!confirm" @click="replace()">{{ tr('替换当前') }}</button>
          <button :disabled="!matches.length || !!confirm" @click="replace(true)">
            {{ tr('全部替换') }}
          </button>
          <button :title="tr('关闭搜索')" @click="find = false"><X /></button>
        </section>
        <section v-if="confirm" class="warning" role="alert">
          <strong>{{ tr('有未保存的修改') }}</strong>
          <button @click="confirm = ''">{{ tr('取消') }}</button>
          <button class="danger" @click="request(confirm, true)">
            {{ confirm === 'close' ? tr('放弃修改') : tr('放弃修改并重新读取') }}
          </button>
        </section>
        <section v-if="error" role="alert" class="warning">
          <strong class="danger">{{ message(error) }} {{ dirty ? tr('草稿已保留') : '' }}</strong>
          <button v-if="!draft" @click="read()">{{ tr('重新读取') }}</button>
          <button v-else-if="error === '远端文件已更改，未覆盖'" :disabled="comparing" @click="compareRemote">
            {{ remoteVersion ? tr('收起远端版本') : tr('查看远端版本') }}
          </button>
        </section>
        <details v-if="remoteVersion" open>
          <summary>{{ tr('远端版本') }} · {{ remoteVersion.encoding }} · {{ remoteVersion.eol }}</summary>
          <pre class="remote-version">{{ remoteVersion.text }}</pre>
        </details>
        <section v-if="recoverable && original" class="warning">
          <button :disabled="busy !== '' || dirty" @click="restoreDraft">{{ tr('恢复本机草稿') }}</button>
        </section>
        <textarea
          v-if="draft"
          ref="area"
          v-model="draft.text"
          :aria-label="tr('文件内容')"
          spellcheck="false"
          autocomplete="off"
          autocapitalize="off"
          :wrap="behavior.wrap ? 'soft' : 'off'"
          :style="{
            tabSize: behavior.tabWidth,
            fontSize: behavior.editorSize ? behavior.editorSize + 'px' : undefined,
            whiteSpace: behavior.wrap ? 'pre-wrap' : 'pre',
            overflowWrap: behavior.wrap ? 'anywhere' : 'normal',
          }"
          :readonly="!!busy || !!confirm"
          @selectionchange="track"
          @click="track"
          @keyup="track"
          @input="track"
        />
        <footer v-if="draft">
          <span role="status">{{ busy || status || (dirty ? tr('有未保存的修改') : tr('已保存')) }}</span>
          <label v-if="draftKey && draft && !recoverable">
            <input v-model="keepDraft" type="checkbox" @change="keepDraft ? storeDraft() : forgetDraft()" />
            {{ tr('保留本机草稿') }}
          </label>
          <span>{{ tr('行 {0}', position[0]) }} · {{ tr('列 {0}', position[1]) }}</span>
          <button v-if="!dirty && draft.encoding === 'UTF-8'" @click="request('GBK')">
            {{ tr('按 GBK 重新读取') }}
          </button>
          <select
            v-model="draft.encoding"
            :disabled="!!busy || !!confirm"
            :aria-label="tr('保存编码')"
            :title="tr('保存编码')"
          >
            <option v-for="name in ['UTF-8', 'UTF-8 BOM', 'GBK', 'UTF-16LE', 'UTF-16BE']" :key="name">
              {{ name }}
            </option>
          </select>
          <select
            v-model="draft.eol"
            :disabled="!!busy || !!confirm"
            :aria-label="tr('换行符')"
            :title="tr('换行符')"
          >
            <option v-if="original?.eol === 'Mixed'" disabled value="Mixed">{{ tr('混合换行') }}</option>
            <option>LF</option>
            <option>CRLF</option>
            <option>CR</option>
          </select>
        </footer>
        <section v-else>{{ busy }}</section>
      </DialogContent></DialogPortal
    ></DialogRoot
  >
</template>
<style scoped>
.ks-modal.editor {
  width: min(1120px, 96vw);
  height: min(860px, 88dvh);
  display: flex;
  flex-direction: column;
  padding: 0;
  overflow: hidden;
  background: var(--paper);
  color: var(--body);
}
header,
footer,
section {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 7px 14px;
  border-bottom: 1px solid var(--line);
  font-size: var(--small);
  flex-wrap: wrap;
}
header {
  flex-wrap: nowrap;
}
.editor h2 {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: var(--ui-size);
}
button,
select {
  padding: 5px 8px;
  display: inline-flex;
  align-items: center;
  background: transparent;
  border: 0;
  border-radius: 4px;
  white-space: nowrap;
  color: inherit;
  font: inherit;
  cursor: pointer;
}
button:hover,
select:hover,
button[aria-pressed='true'] {
  background: var(--select);
}
button:disabled {
  opacity: 0.45;
  cursor: default;
}
svg {
  width: 17px;
  height: 17px;
}
.remote-version {
  max-height: 20vh;
  white-space: pre-wrap;
  overflow: auto;
}
.editor textarea {
  resize: none;
  display: block;
  flex: 1;
  min-height: 0;
  width: 100%;
  padding: 16px 20px;
  margin: 0;
  font: var(--ui-size)/1.65 var(--mono);
  tab-size: 4;
  background: var(--paper);
  color: var(--ink);
  border: 0;
  outline: none;
  white-space: pre;
  user-select: text;
  overflow: auto;
}
footer {
  border-top: 1px solid var(--line);
  border-bottom: 0;
  padding: 3px 12px;
  color: var(--sub);
  font-size: var(--caption);
}
footer span:first-child,
strong {
  margin-right: auto;
}
.find,
.warning,
footer {
  background: var(--wash);
}
.find input {
  background: var(--paper);
  border: 1px solid var(--edge);
  border-radius: 4px;
  padding: 5px 8px;
  flex: 1;
  min-width: 110px;
  color: var(--ink);
}
.danger {
  color: var(--danger);
}
option {
  background: var(--paper);
}
</style>
