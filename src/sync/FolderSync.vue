<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { ArrowDownUp, FolderSync, X } from '@lucide/vue'
import { language } from '../i18n'
type End = { id: string; path: string; label?: string }
type Row = { index: number; path: string; size: string; action: string }
type Task = { ends: End[]; exclude: string; strict: boolean }
const strict = ref(true)
const props = defineProps<{ hosts: { name: string; id: string }[] }>()
const emit = defineEmits<{ refresh: [] }>()
const t = (zh: string, en: string) => (language.value === 'en' ? en : zh)
const dialog = ref<HTMLDialogElement>(),
  ends = ref<End[]>([]),
  exclude = ref(''),
  busy = ref(''),
  status = ref(''),
  paused = ref(false),
  note = ref(''),
  rows = ref<Row[]>([]),
  selected = ref(new Set<number>()),
  token = ref(''),
  page = ref(0),
  hidden = ref(false),
  filter = ref(''),
  backup = ref(false)
const key = 'ease:folder-sync:1'
const tasks = ref<Task[]>([])
try {
  tasks.value = JSON.parse(localStorage.getItem(key) || '[]')
} catch {}
const local = (): End => ({ id: '', path: '' })
function reset() {
  token.value = ''
  rows.value = []
  selected.value.clear()
  page.value = 0
  note.value = ''
  backup.value = false
}
watch([ends, exclude, strict], reset, { deep: true, flush: 'sync' })
function show() {
  hidden.value = false
  dialog.value?.showModal()
}
function open(a: End, b?: End) {
  if (!busy.value) {
    reset()
    ends.value = [a, b || local()]
    exclude.value = ''
    filter.value = ''
  }
  show()
}
function openTasks() {
  if (!ends.value.length) ends.value = [local(), local()]
  show()
}
defineExpose({ open, openTasks })
function close() {
  hidden.value = !!busy.value
  dialog.value?.close()
}
function save() {
  const task = {
    ends: ends.value.map((e) => (e.id ? { ...e } : { ...e, path: '' })),
    exclude: exclude.value,
    strict: strict.value,
  }
  tasks.value = [task, ...tasks.value.filter((x) => JSON.stringify(task) !== JSON.stringify(x))].slice(0, 25)
  localStorage.setItem(key, JSON.stringify(tasks.value))
  note.value = t('任务已保存', 'Task saved')
}
function restore(task: Task) {
  ends.value = task.ends.map((e) => ({ ...e }))
  exclude.value = task.exclude
  strict.value = task.strict ?? true
  reset()
}
function remove(i: number) {
  tasks.value.splice(i, 1)
  localStorage.setItem(key, JSON.stringify(tasks.value))
}
const name = (e: End) =>
  e.id ? props.hosts.find((h) => h.id === e.id)?.name || t('未连接', 'Offline') : t('本机', 'Local')
async function pick(e: End) {
  try {
    const pair = await invoke<[string, string] | null>('sync_pick')
    if (pair) {
      e.path = pair[0]
      e.label = pair[1]
    }
  } catch (e) {
    note.value = String(e)
  }
}
const valid = computed(
  () =>
    ends.value.some((e) => e.id) &&
    ends.value.every((e) => e.path && (!e.id || props.hosts.some((h) => h.id === e.id))),
)
const labels = computed<Record<string, string>>(() => ({
  create: t('新增', 'Add'),
  mkdir: t('建目录', 'New folder'),
  replace: t('同名 · 覆盖', 'Replace'),
  conflict: t('目标已变', 'Conflict'),
  update: t('更新', 'Update'),
  keep: t('保留', 'Keep'),
  blocked: t('不支持', 'Blocked'),
}))
const safe = (x: Row) => ['mkdir', 'create', 'update'].includes(x.action)
const allowed = (x: Row) => !['keep', 'blocked'].includes(x.action)
const filtered = computed(() => rows.value.filter((x) => !filter.value || x.action === filter.value))
const visible = computed(() => filtered.value.slice(page.value * 100, page.value * 100 + 100))
const overwrites = computed(
  () =>
    rows.value.filter(
      (x) => selected.value.has(x.index) && ['replace', 'conflict', 'update'].includes(x.action),
    ).length,
)
watch(filter, () => (page.value = 0))
watch(selected, () => (backup.value = false), { deep: true })
async function control(action: string) {
  try {
    const s = await invoke<string>('sync_control', { action })
    if (busy.value) status.value = s
    if (action === 'pause' || action === 'resume') paused.value = action === 'pause'
  } catch (e) {
    note.value = String(e)
  }
}
async function run(apply: boolean) {
  if (busy.value) return
  busy.value = apply ? 'apply' : 'scan'
  paused.value = false
  status.value = ''
  note.value = ''
  const timer = setInterval(() => control('status'), 450)
  try {
    if (!apply) {
      reset()
      filter.value = ''
      const [id, items] = await invoke<[string, Row[]]>('sync_scan', {
        ends: ends.value,
        strict: strict.value,
        exclude: exclude.value
          .split(',')
          .map((s) => s.trim())
          .filter(Boolean),
      })
      token.value = id
      rows.value = items
      selected.value = new Set(items.filter(safe).map((x) => x.index))
      if (!items.length)
        note.value = strict.value
          ? t('两个目录内容一致', 'Folders match')
          : t('快速比较未发现变化', 'No changes detected in quick mode')
    } else {
      const id = token.value
      token.value = ''
      const issues = await invoke<string[]>('sync_apply', { id, selected: [...selected.value] })
      note.value = issues.length
        ? t('已停止，请核对后重新比较。', 'Stopped. Review and compare again. ') + issues.join(' ')
        : t('同步完成', 'Sync complete')
    }
  } catch (e) {
    note.value = String(e)
  } finally {
    clearInterval(timer)
    busy.value = ''
    if (apply) {
      emit('refresh')
      rows.value = []
      selected.value.clear()
    }
  }
}
</script>
<template>
  <button v-if="hidden" class="sync-chip" @click="show">
    <FolderSync :size="16" />{{ busy ? t('同步中', 'Syncing') : t('查看同步结果', 'View sync result') }}
  </button>
  <dialog ref="dialog" @cancel.prevent="close" @keydown.stop>
    <header>
      <FolderSync :size="19" /><strong>{{ t('同步文件夹', 'Sync folders') }}</strong
      ><span /><button @click="close"><X :size="18" /></button>
    </header>
    <fieldset :disabled="!!busy">
      <details v-if="tasks.length">
        <summary>{{ t('已保存的任务', 'Saved tasks') }} · {{ tasks.length }}</summary>
        <div v-for="(task, i) in tasks" :key="i">
          <button class="path" @click="restore(task)">
            {{ task.ends.map((e) => name(e) + ' ' + (e.id ? e.path : e.label)).join(' → ') }}</button><button
            @click="remove(i)"
          >
            {{ t('移除', 'Remove') }}
          </button>
        </div>
      </details>
      <div v-for="(e, i) in ends" :key="i">
        <b>{{ i ? t('目标', 'To') : t('来源', 'From') }}</b>
        <select v-model="e.id" @change="Object.assign(e, { path: '', label: '' })">
          <option value="">{{ t('本机', 'Local') }}</option>
          <option v-for="h in hosts" :key="h.id" :value="h.id">{{ h.name }}</option>
        </select>
        <input v-if="e.id" v-model="e.path" class="path" placeholder="/home/user" />
        <button v-else class="path" @click="pick(e)">
          {{ e.path ? e.label : t('选择本机目录', 'Choose local folder') + (e.label ? ' · ' + e.label : '') }}
        </button>
        <button v-if="!i" :title="t('交换两端', 'Swap')" @click="ends.reverse()">
          <ArrowDownUp :size="16" />
        </button>
      </div>
      <div>
        <b>{{ t('排除', 'Skip') }}</b><input
          class="path"
          v-model="exclude"
          placeholder=".git, node_modules, *.log"
        /><button :disabled="!valid" @click="save">
          {{ t('保存任务', 'Save task') }}
        </button>
      </div>
      <div>
        <select v-model="strict">
          <option :value="true">{{ t('完整比较', 'Full comparison') }}</option>
          <option :value="false">{{ t('快速比较', 'Quick comparison') }}</option>
        </select>
        <small>{{
          strict
            ? t('读取两端内容 · 保留目标独有文件', 'Reads both sides · Keeps destination-only files')
            : t('大小和时间未变时复用上次结果', 'Reuse hashes when size and time match')
        }}</small>
      </div>
    </fieldset>
    <template v-if="token && rows.length">
      <div>
        <select v-model="filter">
          <option value="">{{ t('全部', 'All') }} · {{ rows.length }}</option>
          <option v-for="(label, k) in labels" :key="k" :value="k">
            {{ label }} · {{ rows.filter((x) => x.action === k).length }}
          </option></select
        ><button @click="selected = new Set(rows.filter(safe).map((x) => x.index))">
          {{ t('默认选择', 'Defaults') }}</button
        ><button @click="selected.clear()">{{ t('清空', 'Clear') }}</button><span /><button
          :disabled="!page"
          @click="page--"
        >
          ‹</button
        >{{ page + 1 }} / {{ Math.max(1, Math.ceil(filtered.length / 100))
        }}<button :disabled="(page + 1) * 100 >= filtered.length" @click="page++">›</button>
      </div>
      <section>
        <label v-for="r in visible" :key="r.index"
          ><input type="checkbox" :disabled="!allowed(r)" v-model="selected" :value="r.index" /><span
            :title="r.path"
            >{{ r.path }}</span
          ><small>{{ r.size }} B</small><em>{{ labels[r.action] }}</em></label
        >
      </section>
      <label v-if="overwrites"
        ><input type="checkbox" v-model="backup" />{{
          t('确认替换或恢复目标文件', 'Confirm replacements or restores')
        }}
        · {{ overwrites }}</label
      >
    </template>
    <p v-if="note || busy" role="status">
      {{
        busy ? (busy === 'scan' ? t('正在比较', 'Comparing') : t('正在同步', 'Syncing')) + ' ' + status : note
      }}
    </p>
    <footer>
      <span /><template v-if="busy"
        ><button v-if="busy === 'apply'" @click="control(paused ? 'resume' : 'pause')">
          {{ paused ? t('继续', 'Resume') : t('当前文件后暂停', 'Pause after file') }}</button
        ><button @click="control('cancel')">{{ t('取消', 'Cancel') }}</button></template
      >
      <template v-else
        ><button :disabled="!valid" @click="run(false)">{{ t('比较差异', 'Compare') }}</button
        ><button
          class="primary"
          :disabled="!token || !selected.size || (!!overwrites && !backup)"
          @click="run(true)"
        >
          {{ t('同步所选', 'Sync selected') }} · {{ selected.size }}
        </button></template
      >
    </footer>
  </dialog>
</template>
<style scoped>
dialog {
  width: min(740px, 94vw);
  max-height: 88vh;
  margin: auto;
  padding: 18px 22px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--paper);
  color: var(--ink);
  font-size: var(--ui-size);
  overflow: auto;
}
dialog::backdrop {
  background: #0006;
}
header,
footer,
div,
label {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 5px 0;
}
fieldset {
  border: none;
  margin: 12px 0;
  padding: 0;
  min-width: 0;
}
section,
details {
  max-height: 32vh;
  overflow: auto;
  border-block: 1px solid var(--line);
  margin: 8px 0;
}
summary {
  cursor: pointer;
  padding: 8px;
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
option {
  background: var(--paper);
}
button {
  cursor: pointer;
}
button:hover,
label:hover {
  background: var(--row);
}
button:disabled {
  opacity: 0.45;
  cursor: default;
}
select {
  max-width: 180px;
}
.path,
span {
  flex: 1;
  text-align: left;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
b,
small,
summary {
  font-size: var(--small);
  color: var(--sub);
  font-weight: 400;
}
b {
  width: 44px;
}
em {
  width: 112px;
  font-style: normal;
  color: var(--accent);
}
.primary {
  background: var(--action);
  color: var(--on-action, #fff);
}
p {
  overflow-wrap: anywhere;
}
footer {
  margin-top: 12px;
}
.sync-chip {
  position: fixed;
  bottom: 36px;
  right: 18px;
  z-index: 1000;
  background: var(--paper);
  box-shadow: 0 2px 16px #0003;
  display: flex;
  gap: 8px;
  align-items: center;
}
</style>
