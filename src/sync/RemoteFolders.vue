<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue'
import { browseDirectory, cancelBrowse } from '../browse'
import { ArrowUp, ChevronRight, CornerDownLeft, Folder, House, Search } from '@lucide/vue'
import { tr, language, countLabel } from '../i18n'
import { join } from '../workspace'
import { remotePath, type SyncHost } from './review'
const props = defineProps<{ host: SyncHost; initial: string }>()
const emit = defineEmits<{ choose: [path: string]; cancel: [] }>()
const t = (zh: string, en: string) => (language.value === 'en' ? en : zh)
const path = ref('')
const current = ref('')
const filter = ref('')
const folders = shallowRef<string[]>([])
const page = ref(0)
const list = ref<HTMLElement>()
const input = ref<HTMLInputElement>()
const loading = ref(false)
const error = ref('')
const size = 80
const filtered = computed(() => {
  const q = filter.value.trim().toLowerCase()
  return q ? folders.value.filter((n) => n.toLowerCase().includes(q)) : folders.value
})
const visible = computed(() => filtered.value.slice(page.value * size, (page.value + 1) * size))
const parent = computed(() => current.value.slice(0, current.value.lastIndexOf('/')) || '/')
const dirty = computed(() => path.value !== current.value)
watch(filter, () => (page.value = 0))
watch([filter, page, current], () => list.value?.scrollTo(0, 0), { flush: 'post' })
let request = 0
function invalidate() {
  cancelBrowse(props)
  request++
  loading.value = false
  error.value = ''
}
async function browse(candidate: string) {
  invalidate()
  if (candidate !== '.' && !remotePath(candidate)) {
    error.value = tr('请输入绝对路径')
    return
  }
  const token = request
  path.value = candidate
  loading.value = true
  try {
    const listing = await browseDirectory(props, props.host.id, candidate)
    if (!listing || token !== request) return
    const [resolved, entries] = listing
    if (!remotePath(resolved)) throw Error('Invalid path')
    current.value = path.value = resolved
    folders.value = entries
      .filter((e) => e.dir && e.name && e.name !== '.' && e.name !== '..' && !e.name.includes('/'))
      .map((e) => e.name)
    filter.value = ''
    page.value = 0
  } catch {
    if (token === request) error.value = tr('目录不可用，请重新选择')
  } finally {
    if (token === request) loading.value = false
  }
}
function place(event: Event) {
  const field = event.target as HTMLSelectElement
  void browse(field.value)
  field.value = ''
}
function searchKey(e: KeyboardEvent) {
  if (!e.isComposing && filtered.value.length === 1 && !loading.value && !dirty.value)
    void browse(join(current.value, filtered.value[0]))
}
onMounted(() => {
  void browse(props.initial || props.host.paths.find((p) => p !== '/') || '.')
  nextTick(() => input.value?.select())
})
onBeforeUnmount(invalidate)
</script>

<template>
  <div class="folder-chooser">
    <p class="machine">
      {{ host.name }}<span v-if="host.name !== host.address"> · {{ host.address }}</span>
    </p>
    <div class="navigation">
      <button type="button" :title="tr('主目录')" :aria-label="tr('主目录')" @click="browse('.')">
        <House />
      </button>
      <button
        type="button"
        :title="tr('上一级')"
        :aria-label="tr('上一级')"
        :disabled="!current || current === '/'"
        @click="browse(parent)"
      >
        <ArrowUp />
      </button>
      <input
        ref="input"
        type="text"
        v-model="path"
        :aria-label="tr('远程绝对路径')"
        autocomplete="off"
        spellcheck="false"
        @input="invalidate"
        @keydown.enter.prevent="!$event.isComposing && browse(path)"
      />
      <button type="button" :title="tr('转到路径')" :aria-label="tr('转到路径')" @click="browse(path)">
        <CornerDownLeft />
      </button>
    </div>
    <div class="tools">
      <label
        ><Search /><input
          v-model="filter"
          :aria-label="t('筛选子目录', 'Filter folders')"
          :placeholder="t('筛选子目录', 'Filter folders')"
          @keydown.enter.prevent="searchKey"
      /></label>
      <select v-if="host.paths.length" :aria-label="tr('常用位置')" value="" @change="place">
        <option disabled value="">{{ tr('常用位置') }}</option>
        <option v-for="p in host.paths" :key="p" :value="p">{{ p }}</option>
      </select>
    </div>
    <div ref="list" class="dirs" :aria-busy="loading">
      <p v-if="error" role="alert">{{ error }}</p>
      <p v-else-if="loading" role="status">{{ tr('检查中…') }}</p>
      <p v-else-if="dirty">{{ t('按 Enter 打开目录', 'Press Enter to open the folder') }}</p>
      <p v-else-if="!visible.length">{{ filter ? tr('无匹配') : t('没有子目录', 'No subfolders') }}</p>
      <template v-else
        ><button
          type="button"
          v-for="name in visible"
          :key="name"
          :title="join(current, name)"
          @click="browse(join(current, name))"
        >
          <Folder /><span>{{ name }}</span
          ><ChevronRight /></button
      ></template>
    </div>
    <div class="buttons">
      <small>{{ countLabel('文件夹', dirty || error ? 0 : filtered.length) }}</small>
      <template v-if="!dirty && filtered.length > size">
        <button type="button" :disabled="!page" @click="page--">{{ tr('上一页') }}</button>
        <button type="button" :disabled="(page + 1) * size >= filtered.length" @click="page++">
          {{ tr('下一页') }}
        </button>
      </template>
      <button type="button" @click="emit('cancel')">{{ tr('取消') }}</button>
      <button
        type="button"
        class="choose"
        :disabled="!current || loading || !!error || dirty"
        @click="emit('choose', current)"
      >
        {{ t('选择此目录', 'Use this folder') }}
      </button>
    </div>
  </div>
</template>
<style scoped>
.machine {
  color: var(--sub);
  font-size: var(--small);
  overflow-wrap: anywhere;
  margin: 12px 0;
}
.navigation,
.tools,
.buttons,
label,
button {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}
label,
.navigation input,
.tools select {
  background: var(--wash);
  border-radius: 5px;
  padding: 6px 9px;
}
.tools {
  margin: 10px 0;
}
input,
select,
button {
  min-width: 0;
  font: inherit;
  color: inherit;
  border: 0;
  background: transparent;
}
input,
label,
span {
  flex: 1;
}
.tools select {
  max-width: 46%;
}
option {
  background: var(--paper);
}
svg {
  width: 16px;
  height: 16px;
  flex: none;
  color: var(--sub);
}
button {
  padding: 7px 9px;
  cursor: pointer;
  border-radius: 5px;
  justify-content: center;
}
button:hover:enabled {
  background: var(--row);
}
button:disabled {
  opacity: 0.45;
  cursor: default;
}
.dirs {
  height: clamp(128px, 36vh, 320px);
  overflow: auto;
  border-block: 1px solid var(--line);
  padding: 4px 0;
}
.dirs button {
  width: 100%;
  text-align: left;
}
.dirs button svg:first-child {
  color: var(--folder-edge);
  fill: var(--folder);
}
.dirs span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.dirs p {
  color: var(--sub);
  text-align: center;
  padding: 18px 0;
  font-size: var(--small);
}
.dirs p[role='alert'] {
  color: var(--danger);
}
.buttons {
  justify-content: flex-end;
  margin-top: 14px;
  flex-wrap: wrap;
}
small {
  margin-right: auto;
  color: var(--sub);
}
.buttons .choose,
.buttons .choose:hover:enabled {
  color: var(--on-action, #fff);
  background: var(--action);
  padding-inline: 14px;
}
</style>
