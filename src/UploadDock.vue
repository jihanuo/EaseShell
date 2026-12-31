<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount, nextTick, watch } from 'vue'
import { browseDirectory, cancelBrowse } from './browse'
import { ArrowRight, ChevronDown, FileUp, Folder } from '@lucide/vue'
import { tr, countLabel, message } from './i18n'
import { type Dock, validImage, fileText } from './exchange'
import { type Entry, format, endpoint } from './workspace'

const props = defineProps<{ model: Dock; busy: boolean }>()
const emit = defineEmits<{ cancel: []; confirm: [path: string, entries: Entry[], skip: boolean]; text: [] }>()
const m = props.model
const path = ref(m.path),
  verified = ref(''),
  entries = ref<Entry[]>([]),
  checking = ref(false),
  error = ref(''),
  expanded = ref(false),
  skip = ref(false)
const bar = ref<HTMLElement>(),
  input = ref<HTMLInputElement>()
const label = computed(() =>
  m.choices.length === 1 ? m.choices[0].name : countLabel('项', m.choices.length),
)
const conflict = computed(() =>
  m.choices.some(
    (c, i) =>
      entries.value.some((item) => item.name === c.name) ||
      m.choices.slice(0, i).some((p) => p.name === c.name),
  ),
)
const valid = computed(
  () => !!verified.value && !props.busy && !checking.value && (!m.image || validImage(m.choices[0].name)),
)
let epoch = 0
async function check(candidate: string) {
  cancelBrowse(props)
  const ticket = ++epoch
  verified.value = ''
  error.value = ''
  checking.value = false
  if (!candidate) return
  if (candidate !== '.' && !fileText(candidate)) {
    error.value = '请输入绝对路径'
    return
  }
  checking.value = true
  try {
    const listing = await browseDirectory(props, m.h.id, candidate)
    if (!listing || ticket !== epoch) return
    const [dir, items] = listing
    entries.value = items
    verified.value = dir
    path.value = dir
  } catch {
    if (ticket === epoch) error.value = '目录不可用，请重新选择'
  } finally {
    if (ticket === epoch) checking.value = false
  }
}
function edit() {
  cancelBrowse(props)
  ++epoch
  checking.value = false
  verified.value = ''
  error.value = ''
}
function select(value: string) {
  path.value = value
  void check(value)
}
function confirm() {
  if (!bar.value?.contains(document.activeElement) || props.busy || checking.value) return
  if (!verified.value) {
    void check(path.value)
    return
  }
  if (valid.value) emit('confirm', verified.value, entries.value, conflict.value && skip.value)
}
function escape(e: KeyboardEvent) {
  if (!e.isComposing && e.key === 'Escape') {
    e.preventDefault()
    e.stopImmediatePropagation()
    if (!props.busy) emit('cancel')
  }
}
onMounted(() => {
  window.addEventListener('keydown', escape, true)
  void check(m.path)
  nextTick(() => {
    if (!m.path) input.value?.focus()
    else bar.value?.focus()
  })
})
onBeforeUnmount(() => {
  cancelBrowse(props)
  ++epoch
  window.removeEventListener('keydown', escape, true)
})
watch(path, () => {
  m.error = ''
})
</script>
<template>
  <section
    ref="bar"
    tabindex="-1"
    class="upload-dock"
    role="region"
    :aria-label="tr('确认上传')"
    @keydown.stop
    @keydown.enter="
      !$event.isComposing && !$event.repeat && ($event.target === bar || $event.target === input) && confirm()
    "
  >
    <div v-if="expanded" class="dock-items">
      <div v-for="c of m.choices" :key="c.token">
        <span>{{ c.name }}</span><small>{{ c.dir ? tr('文件夹') : format(c.size) }}</small>
      </div>
    </div>
    <div class="dock-row">
      <img v-if="m.image" :src="'data:image/png;base64,' + m.image" :alt="tr('截图预览')" />
      <FileUp v-else />
      <template v-if="m.image">
        <input v-model="m.choices[0].name" maxlength="224" :aria-label="tr('图片名称')" spellcheck="false" />
        <small>{{ format(m.choices[0].size) }}</small>
      </template>
      <button v-else class="dock-name" :title="label" @click="expanded = !expanded">
        <span>{{ label }}</span><ChevronDown />
      </button>
      <ArrowRight /><b :title="endpoint(m.h)"
        ><em v-if="m.h.production">{{ tr('生产主机 · ') }}</em
        >{{ m.h.user }}@{{ m.h.name }}</b
      >
      <div class="dock-path">
        <input
          v-if="m.terminal"
          ref="input"
          v-model="path"
          :aria-label="tr('选择远程目录')"
          :placeholder="tr('选择远程目录')"
          spellcheck="false"
          @input="edit"
          @change="!verified && check(path)"
        />
        <span v-else :title="path">{{ path }}</span>
        <label v-if="m.terminal" :title="tr('选择远程目录')"
          ><Folder /><select
            :aria-label="tr('常用位置')"
            value=""
            @change="
              select(($event.target as HTMLSelectElement).value)
              ;($event.target as HTMLSelectElement).value = ''
            "
          >
            <option disabled value="">{{ tr('选择远程目录') }}</option>
            <option value=".">{{ tr('主目录') }}</option>
            <option v-for="p in m.options" :key="p" :value="p">{{ p }}</option>
          </select></label
        >
      </div>
      <select v-if="conflict && verified" v-model="skip" :aria-label="tr('同名文件')">
        <option :value="false">{{ tr('保留两份') }}</option>
        <option :value="true">{{ tr('跳过') }}</option>
      </select>
      <button v-if="m.text" class="ks-btn" :disabled="busy" @click="emit('text')">
        {{ tr('改为粘贴文字') }}
      </button>
      <button class="ks-btn" :disabled="busy" @click="emit('cancel')">{{ tr('取消') }}</button>
      <button class="ks-btn main" :disabled="!valid" @click="confirm">
        {{ checking ? tr('检查中…') : tr('上传') }}
      </button>
    </div>
    <small v-if="m.cut">{{ tr('仅复制，保留本地原件') }}</small>
    <small v-if="m.rejected.length" class="issue"
      >{{ tr('已排除 {0} 项', m.rejected.length) }} · {{ m.rejected.join('、') }}</small
    >
    <small v-if="error || m.error" class="issue" role="alert">{{ message(m.error || error) }}</small>
    <small v-else-if="m.image && !validImage(m.choices[0].name)" class="issue">{{
      tr('请使用 PNG 文件名')
    }}</small>
  </section>
</template>
<style scoped>
.upload-dock {
  position: absolute;
  bottom: 8px;
  left: 10px;
  right: 10px;
  z-index: 14;
  outline: none;
  padding: 8px 10px;
  background: var(--surface, var(--paper));
  color: var(--ink);
  border: 1px solid var(--edge);
  border-radius: 7px;
  box-shadow: var(--shadow);
  font-size: var(--small);
}
.upload-dock:focus-within {
  border-color: color-mix(in srgb, var(--accent) 45%, var(--edge));
}
.dock-row,
.dock-name,
.dock-path,
.dock-path label {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}
.dock-row {
  gap: 8px;
  flex-wrap: wrap;
}
.dock-row img {
  width: 50px;
  height: 38px;
  object-fit: contain;
}
.dock-row b,
.dock-row span {
  display: block;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.dock-row b {
  max-width: 25%;
  font-weight: 550;
}
.dock-row em,
.issue {
  color: var(--danger);
  font-style: normal;
}
.dock-name {
  max-width: 24%;
}
.dock-path {
  flex: 1 1 180px;
  background: var(--wash);
  padding: 3px 6px;
  border-radius: 4px;
  font-family: var(--mono);
}
.dock-path label {
  position: relative;
  cursor: pointer;
}
.dock-path select {
  position: absolute;
  inset: 0;
  opacity: 0;
  width: 100%;
  cursor: pointer;
}
.dock-row input {
  background: none;
  border: 0;
  min-width: 0;
  max-width: 200px;
  width: 20%;
  color: var(--ink);
  outline-offset: 2px;
}
.dock-path input {
  flex: 1;
  max-width: none;
  height: 25px;
  font-family: var(--mono);
}
.dock-items {
  max-height: 28vh;
  overflow: auto;
  padding-bottom: 6px;
}
.dock-items div {
  display: flex;
  justify-content: space-between;
  gap: 20px;
}
.upload-dock > small {
  display: block;
  margin-top: 5px;
  max-height: 7em;
  overflow: auto;
  overflow-wrap: anywhere;
}
</style>
