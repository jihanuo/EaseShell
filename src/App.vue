<script setup lang="ts">
import CommandPalette, { type WorkspaceCommand } from './CommandPalette.vue'
import RemoteEditor from './RemoteEditor.vue'
import HostForm from './HostForm.vue'
import ImportHosts from './ImportHosts.vue'
import SecretField from './SecretField.vue'
import { computed, nextTick, onMounted, onBeforeUnmount, reactive, ref, watch } from 'vue'
import {
  TabsRoot,
  TabsList,
  TabsTrigger,
  ContextMenuRoot,
  ContextMenuTrigger,
  ContextMenuPortal,
  ContextMenuContent,
  ContextMenuItem,
  DropdownMenuRoot,
  DropdownMenuTrigger,
  DropdownMenuPortal,
  DropdownMenuContent,
  DropdownMenuItem,
  DialogRoot,
  DialogPortal,
  DialogOverlay,
  DialogContent,
  DialogTitle,
  DialogDescription,
  DialogClose,
  CollapsibleRoot,
  CollapsibleTrigger,
  CollapsibleContent,
} from 'reka-ui'
import {
  PanelLeft,
  Settings,
  SquareTerminal,
  PanelLeftClose,
  Search,
  Plus,
  X,
  Server,
  Database,
  Cpu,
  ChevronDown,
  ChevronRight,
  ChevronLeft,
  Pencil,
  Trash2,
  ShieldCheck,
  Unplug,
  KeyRound,
  Pin,
  PinOff,
  FileUp,
  Sun,
  Moon,
  List,
  Rows3,
  Columns2,
  PanelRightOpen,
  PanelRightClose,
  FolderSync,
  Link2,
  Unlink,
  ArrowRightLeft,
  ArrowUpDown,
  ArrowDown,
  ArrowUp,
  ArrowDownToLine,
  ArrowUpFromLine,
  Folder,
  FolderOpen,
  FolderPlus,
  FolderUp,
  FilePlus,
  FolderInput,
  Files,
  FileText,
  FileCode2,
  FileImage,
  FileSliders,
  FileSpreadsheet,
  File,
  Ellipsis,
  RefreshCw,
  Terminal,
  HardDrive,
  CornerDownLeft,
  CircleCheck,
  Info,
  Copy,
  Eye,
  Link,
  Inbox,
} from '@lucide/vue'

import Permissions from './Permissions.vue'
import { terminalDirectory, folderCommand } from './workspace'
import Preferences from './Preferences.vue'
import { tr, message, countLabel, language, uiSize, terminalSize } from './i18n'
import WindowControls from './WindowControls.vue'
import ThemePicker from './ThemePicker.vue'
import { themeId } from './terminalThemes'
import logo from '../src-tauri/logo.svg?url'
import { invoke, Channel, isTauri } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { defineAsyncComponent } from 'vue'
const TerminalPane = defineAsyncComponent(() => import('./TerminalPane.vue'))
import {
  type Snapshot,
  type Host,
  type Job,
  type Entry,
  type Item,
  type Flow,
  type Choice,
  destination,
  endpoint,
  folderState,
  fresh,
  format,
  join,
  pending,
  nextJob,
  planItems,
  canRetry,
  type Existing,
} from './workspace'
type View = Host & ReturnType<typeof folderState>
type Tab = {
  ordinal: number
  twin?: string
  rightTerm?: boolean
  pair?: string
  cwd?: string
  follow?: boolean
  dual?: boolean
  side?: number
  right?: View
  id: string
  h: View
  ended: string
  ready: boolean
}
const hosts = ref<Host[]>([]),
  groups = ref<string[]>([]),
  tabs = ref<Tab[]>([]),
  jobs = ref<Job[]>([])
const settingsOpen = ref(false)
const importing = ref(false)
const recentHosts = computed(() =>
  [...hosts.value]
    .sort((a, b) => Number(!!b.pinned) - Number(!!a.pinned) || (b.lastUsed || 0) - (a.lastUsed || 0))
    .slice(0, 5),
)
async function imported(count: number) {
  importing.value = false
  await reload()
  sidebarQuery.value = ''
  tell(tr('已导入 {0} 台主机', count))
}
async function pinHost(h: Host) {
  try {
    await invoke('pin_host', { id: h.id, pinned: !h.pinned })
    await reload()
  } catch (e) {
    tell(e)
  }
}
function cloneProfile(h: Host) {
  edit()
  draft.value = {
    ...h,
    id: '',
    revision: 0,
    name: '',
    pinned: false,
    lastUsed: 0,
    keyPath: null,
    agentId: null,
    agentLabel: null,
  }
}
async function copySsh(h: Host) {
  if (!/^[a-zA-Z0-9_.%-]+$/.test(h.user) || !/^[a-zA-Z0-9.:%_-]+$/.test(h.address) || h.user.startsWith('-'))
    return tell(tr('请检查主机名、用户名、地址和端口'))
  try {
    await navigator.clipboard.writeText(
      'ssh ' + (h.port === 22 ? '' : '-p ' + h.port + ' ') + h.user + '@' + h.address,
    )
    tell(tr('已复制 SSH 命令'))
  } catch (e) {
    tell(e)
  }
}
const mode = ref('dark'),
  terminalTheme = ref('auto'),
  previewTheme = ref<string | null>(null),
  compact = ref(false),
  folded = ref(false),
  mobileNav = ref(false),
  vault = ref(false)
const active = ref(''),
  focusedHost = ref(''),
  current = computed(() => tabs.value.find((t) => t.id === active.value))
const blank = { ...fresh(), ...folderState() }
const fileTab = computed(() => (current.value?.id.startsWith('f') ? current.value : undefined))
const splitTerm = computed(() => {
  const tab = fileTab.value
  return tab?.pair ? tabs.value.find((t) => t.id === tab.pair && t.h.id === tab.h.id) : undefined
})
const dual = computed(() => !!(fileTab.value?.dual && fileTab.value.right))
const twin = computed(() => {
  const t = current.value
  if (!t?.twin) return
  return tabs.value.find((p) => p.id === t.twin && p.twin === t.id)
})
function visibleTerm(t: Tab) {
  return active.value === t.id || splitTerm.value === t || twin.value === t
}
function focusPane(t: Tab) {
  if (twin.value === t) active.value = t.id
}
function separate(t: Tab) {
  const other = tabs.value.find((p) => p.id === t.twin)
  if (other && other.twin === t.id) {
    other.twin = undefined
    other.rightTerm = false
  }
  t.twin = undefined
  t.rightTerm = false
}
function splitTerminal(t: Tab) {
  if (busy.value || t.ended || offline.has(t.h.id) || !t.ready) return
  separate(t)
  openTab(t.h, false, true)
  const right = current.value
  if (!right || right.id === t.id) return
  t.twin = right.id
  right.twin = t.id
  right.rightTerm = true
}
const divided = computed(() => !!splitTerm.value || dual.value || !!twin.value)
const side = computed(() => (dual.value && fileTab.value?.side === 1 ? 1 : 0))
const host = computed(() => (side.value === 1 ? fileTab.value!.right! : (current.value?.h ?? blank)))
const other = computed(() =>
  dual.value ? (side.value === 1 ? fileTab.value!.h : fileTab.value!.right) : undefined,
)
const ratio = ref(50)
function resizePanels(e: PointerEvent) {
  const el = e.currentTarget as HTMLElement
  if (!el.hasPointerCapture(e.pointerId)) return
  const rect = el.parentElement!.getBoundingClientRect()
  ratio.value = Math.max(32, Math.min(68, Math.round(((e.clientX - rect.left) * 100) / rect.width)))
}
function views(tab: Tab) {
  return tab.right ? [tab.h, tab.right] : [tab.h]
}
function choosePane(i: number) {
  if (!fileTab.value || i === side.value || !dual.value) return
  fileTab.value.side = i
  editingPath.value = false
  searchShown.value = !!host.value.filter
}
function singlePane() {
  const f = fileTab.value
  if (!f) return
  syncEpoch++
  if (side.value === 1 && f.right) [f.h, f.right] = [f.right, f.h]
  f.pair = undefined
  f.dual = false
  f.side = 0
  f.follow = false
  editingPath.value = false
}
function dualPane() {
  const f = fileTab.value
  if (!f || busy.value || !f.h.path) return
  singlePane()
  f.dual = true
  if (!f.right) {
    f.right = reactive({ ...f.h, ...folderState() })
    void load(f.right, f.h.path)
  } else void load(f.right, f.right.path || f.h.path)
}
function splitPane(t?: Tab) {
  const h = current.value?.h
  if (!h || busy.value || offline.has(h.id)) return
  if (splitTerm.value) {
    singlePane()
    return
  }
  let terminal = t ?? existingTab(h, false)
  if (!terminal) {
    openTab(h, false)
    terminal = current.value
  }
  if (!terminal || terminal.ended) return
  openTab(h, true)
  singlePane()
  if (fileTab.value) fileTab.value.pair = terminal.id
}
async function copyFolderCommand() {
  const command = folderCommand(host.value.path)
  if (!command) return tell('路径无效')
  try {
    await navigator.clipboard.writeText(command)
    tell('已复制命令，请在终端确认后粘贴')
  } catch {
    tell('无法访问剪贴板')
  }
}
let syncEpoch = 0
function receiveDirectory(tab: Tab, uri: string) {
  const path = terminalDirectory(uri, tab.h.address)
  if (tab.cwd === path || tab.ended) return
  tab.cwd = path
  if (tab === splitTerm.value) syncEpoch++
}
async function syncFolder(view: View, path: string, term?: Tab) {
  if (busy.value || modal.value || offline.has(view.id)) return
  if (!path) {
    action('path')
    return tell('未收到匹配的终端目录，可按 Ctrl+L 输入路径')
  }
  const epoch = ++syncEpoch,
    tab = fileTab.value,
    source = host.value,
    request = view.request
  const stale = () =>
    epoch !== syncEpoch ||
    fileTab.value !== tab ||
    (!term && (source !== host.value || source.path !== path || other.value !== view)) ||
    request !== view.request ||
    modal.value ||
    busy.value ||
    editingPath.value ||
    !!incoming ||
    !!outgoing ||
    offline.has(view.id) ||
    (term && (term !== splitTerm.value || term.ended || term.cwd !== path))
  try {
    const [p, items] = await invoke<[string, Entry[]]>('browse', { id: view.id, path })
    if (stale()) return
    setDirectory(view, p, items)
  } catch {
    if (!stale()) tell('目录不可用，已保留当前目录')
  }
}
function toggleFollow() {
  const f = fileTab.value
  if (!f) return
  f.follow = !f.follow
  syncEpoch++
  if (f.follow && !splitTerm.value?.cwd) tell('已开启目录跟随，等待终端报告路径')
}

const connected = (h: Host) => tabs.value.some((t) => t.h.id === h.id)
const offline = reactive(new Set<string>())
async function checkConnection(h: Host) {
  const alive = await invoke<boolean>('session_alive', { id: h.id })
  if (!alive && connected(h)) {
    offline.add(h.id)
    for (const t of tabs.value) {
      if (t.h.id === h.id && t.id.startsWith('f')) {
        t.follow = false
        for (const view of views(t)) {
          view.request++
          view.error = 'SSH 连接已断开'
          view.entries = []
          view.selected = []
          view.loading = false
        }
      }
    }
  }
  return alive
}
function terminalEnded(t: Tab, message: string) {
  t.cwd = undefined
  t.ended = message
  void checkConnection(t.h).catch(tell)
}
const isFiles = computed(() => active.value.startsWith('f'))
const queue = computed(() => jobs.value.filter(pending))
const selected = computed(() => host.value.selected)

const sidebarQuery = ref(''),
  sidebarSearch = ref<HTMLInputElement>(),
  groupOpen = reactive<Record<string, boolean>>(Object.create(null))
const draft = ref(fresh()),
  oldGroup = ref(''),
  newName = ref(''),
  modal = ref(''),
  problem = ref(''),
  busy = ref(false)
const pin = ref(''),
  secretField = ref<{ focus: () => void }>(),
  canUseSaved = ref(false),
  trusted = ref(false),
  saved = ref(false),
  remember = ref(false),
  secret = ref(''),
  wantFiles = ref(false)
const flow = ref<Flow>(),
  toast = ref(''),
  searchShown = ref(false),
  dropPath = ref('')
let loaded = false,
  toastTimer = 0
function tell(s: unknown) {
  toast.value = String(s)
  clearTimeout(toastTimer)
  toastTimer = window.setTimeout(() => (toast.value = ''), 4500)
}
function toggleSidebar(open: boolean) {
  folded.value = !open
  mobileNav.value = open
}
function resetSecret() {
  secret.value = ''
  remember.value = false
}
function matches(g: string) {
  return hosts.value.filter(
    (h) =>
      h.group === g &&
      [h.name, h.address, h.user, g].some((v) =>
        v.toLowerCase().includes(sidebarQuery.value.trim().toLowerCase()),
      ),
  )
}
async function reload() {
  const data = await invoke<Snapshot>('workspace')
  hosts.value = data.hosts
  groups.value = [...data.groups, '']
  for (const g of groups.value) groupOpen[g] ??= true
  if (!loaded) {
    mode.value = data.theme === 'light' ? 'light' : 'dark'
    terminalTheme.value = themeId(data.terminalTheme)
    compact.value = data.compact
    language.value = data.reading?.language ?? 'zh-CN'
    uiSize.value = data.reading?.uiSize ?? 15
    terminalSize.value = data.reading?.terminalSize ?? 16
    if (data.layout) {
      ratio.value = data.layout.ratio
      folded.value = data.layout.folded
      parallel.value = data.layout.parallel
    }
    vault.value = data.vault
    loaded = true
  }
}
watch(
  [mode, compact, terminalTheme, language, uiSize, terminalSize],
  () => {
    document.documentElement.dataset.ease = mode.value
    document.documentElement.lang = language.value
    document.documentElement.style.setProperty('--ui-size', uiSize.value + 'px')
    if (loaded)
      invoke('preference', {
        theme: mode.value,
        compact: compact.value,
        terminalTheme: terminalTheme.value,
        reading: { language: language.value, uiSize: uiSize.value, terminalSize: terminalSize.value },
      }).catch(tell)
  },
  { flush: 'sync', immediate: true },
)
const sort = computed(() => host.value.sort),
  asc = computed(() => host.value.asc)
function selectSort(field: typeof sort.value) {
  const h = host.value
  h.asc = h.sort === field ? !h.asc : field === 'name'
  h.sort = field
}
function sorted(h: View) {
  return h.entries
    .filter((e) => h.hidden || !e.name.startsWith('.'))
    .filter((e) => e.name.toLowerCase().includes(h.filter.toLowerCase()))
    .sort((a, b) => {
      if (a.dir !== b.dir) return a.dir ? -1 : 1
      return (
        (h.asc ? 1 : -1) *
        (h.sort === 'name'
          ? a.name.localeCompare(b.name, language.value, { numeric: true })
          : (a[h.sort] ?? 0) - (b[h.sort] ?? 0))
      )
    })
}
const panels = computed(() => {
  const f = fileTab.value
  if (!f) return []
  return (dual.value ? views(f) : [f.h]).map((view) => {
    const rows = sorted(view)
    return {
      view,
      rows,
      counts: rows.filter((e) => e.dir).length,
      segments: view.path.split('/').filter(Boolean),
      selected: view.selected,
      sort: view.sort,
      asc: view.asc,
    }
  })
})
const rows = computed(() => panels.value[side.value]?.rows ?? [])
function displayTime(x: { modified?: number | null }) {
  return x.modified == null ? '—' : new Date(x.modified * 1000).toLocaleString('sv-SE').slice(0, 16)
}
const windowsDesktop = navigator.platform.startsWith('Win')
const customFrame = windowsDesktop && isTauri()
const lists = new WeakMap<View, HTMLElement>()
function mountedList(view: View, el: unknown) {
  if (el instanceof HTMLElement && lists.get(view) !== el) {
    lists.set(view, el)
    el.scrollTop = view.scroll
  }
}
function paneInput(selector: string) {
  return document.querySelector<HTMLInputElement>('.ks-file-pane.working ' + selector)
}
const editingPath = ref(false)
const pathDraft = ref('')
const tabScroll = ref<HTMLElement>()
const tabStrip = ref<HTMLElement>()
const clippedTabs = ref(false)

function showActiveTab() {
  tabStrip.value?.querySelector('.ks-tab.chosen')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
}
function scrollTabs(e: WheelEvent) {
  if (!clippedTabs.value || !tabScroll.value || e.ctrlKey || !e.deltaY || e.deltaX) return
  e.preventDefault()
  tabScroll.value.scrollLeft += e.deltaY * (e.deltaMode === 1 ? 14 : 1)
}
const editor = ref<{ view: View; path: string }>()
async function refreshEditorDirectory() {
  const target = editor.value
  if (!target) return
  const dir = target.path.slice(0, target.path.lastIndexOf('/')) || '/'
  if (target.view.path === dir) await load(target.view, dir)
  await refreshPeer(target.view, dir)
}
const menuItems = computed(() => [
  ...(selected.value.length === 1 && host.value.entries.some((e) => e.regular && e.name === selected.value[0])
    ? [{ label: '编辑文件', icon: Pencil, action: 'editor' }]
    : []),
  ...(selected.value.length ? [{ label: '下载到…', icon: ArrowDownToLine, action: 'download' }] : []),
  ...(selected.value.length ? [{ label: '复制远程路径', icon: Copy, action: 'copy' }] : []),
  { label: '上传文件…', icon: ArrowUpFromLine, action: 'upload' },
  ...(windowsDesktop ? [{ label: '粘贴文件上传', icon: Copy, action: 'paste' }] : []),
  { label: '上传文件夹…', icon: FolderUp, action: 'folder' },
  { label: '新建文件', icon: FilePlus, action: 'create' },
  { label: '新建文件夹', icon: FolderPlus, action: 'mkdir' },
  ...(selected.value.length === 1
    ? [
        { label: '重命名', icon: Pencil, action: 'rename' },
        { label: '修改权限', icon: ShieldCheck, action: 'chmod' },
      ]
    : []),
  ...(selected.value.length
    ? [
        { label: dual.value ? '复制到另一栏' : '复制到…', icon: Files, action: 'duplicate' },
        { label: dual.value ? '移动到另一栏' : '移动到…', icon: FolderInput, action: 'move' },
        { label: '删除…', icon: Trash2, action: 'remove' },
      ]
    : []),
  ...(selected.value.length === 1 ? [{ label: '文件属性', icon: Info, action: 'details' }] : []),
  { label: '刷新', icon: RefreshCw, action: 'refresh' },
  { label: host.value.hidden ? '不显示隐藏文件' : '显示隐藏文件', icon: Eye, action: 'hidden' },
  { label: '转到路径…', icon: Link, action: 'path' },
])

function toggleSearch() {
  searchShown.value = !searchShown.value
  if (searchShown.value) nextTick(() => paneInput('.ks-filequery input')?.focus())
  else {
    host.value.filter = ''
    host.value.selected = []
  }
}

function pick(x: Entry, e: MouseEvent | KeyboardEvent) {
  if (ignoreClick && e instanceof MouseEvent && e.detail > 0) return
  const h = host.value,
    n = x.name
  const i = rows.value.findIndex((r) => r.name === h.anchor),
    j = rows.value.indexOf(x)
  if (e.shiftKey && i >= 0 && j >= 0)
    h.selected = rows.value.slice(Math.min(i, j), Math.max(i, j) + 1).map((r) => r.name)
  else if (e.ctrlKey || e.metaKey)
    h.selected = h.selected.includes(n) ? h.selected.filter((v) => v !== n) : [...h.selected, n]
  else h.selected = [n]
  if (!e.shiftKey) h.anchor = n
}
function openEntry(x: Entry) {
  if (x.dir) nav(join(host.value.path, x.name))
  else {
    host.value.selected = [x.name]
    action(x.regular ? 'editor' : 'details')
  }
}
function context(e: MouseEvent) {
  const row = (e.target as HTMLElement).closest<HTMLElement>('[data-file]')
  if (!row) host.value.selected = []
  else if (!selected.value.includes(row.dataset.file!)) host.value.selected = [row.dataset.file!]
}

function focusSearch() {
  folded.value = false
  mobileNav.value = true
  nextTick(() => sidebarSearch.value?.select())
}
const firstResult = computed(() => {
  if (!sidebarQuery.value.trim()) return
  for (const group of groups.value) {
    const result = matches(group)[0]
    if (result) return result
  }
})
function searchKeys(e: KeyboardEvent) {
  if (e.isComposing) return
  if (e.key === 'Enter' && firstResult.value && !e.repeat) {
    e.preventDefault()
    void open(firstResult.value, e.shiftKey)
  } else if (e.key === 'Escape' && sidebarQuery.value) {
    e.stopPropagation()
    sidebarQuery.value = ''
  }
}
const palette = ref(false)
function switchTab(delta: number, move = false) {
  const a = tabs.value,
    n = a.length
  if (n < 2) return
  const i = a.findIndex((t) => t.id === active.value)
  if (i < 0) return
  const j = (i + delta + n) % n
  if (move) {
    a.splice(j, 0, ...a.splice(i, 1))
    nextTick(showActiveTab)
  } else active.value = a[j].id
}
const commands = computed<WorkspaceCommand[]>(() => {
  const t = current.value
  const actions: WorkspaceCommand[] = []
  if (t && !offline.has(t.h.id)) {
    if (t.id.startsWith('t')) {
      if (twin.value)
        actions.push({ title: tr('拆分为独立标签'), icon: PanelRightClose, run: () => separate(t) })
      else if (t.ready && !t.ended)
        actions.push({ title: tr('并排打开新终端'), icon: Columns2, run: () => splitTerminal(t) })
      actions.push({ title: tr('打开文件'), icon: FolderOpen, run: () => switchView(t.h, true) })
    } else if (t.h.path) {
      actions.push(
        dual.value
          ? { title: tr('仅保留此栏'), icon: PanelRightClose, run: singlePane }
          : { title: tr('双栏文件管理'), icon: Columns2, run: dualPane },
      )
      actions.push({ title: tr('上传文件…'), icon: ArrowUpFromLine, run: () => action('upload') })
    }
    if (!t.ended)
      actions.push({
        title: splitTerm.value ? tr('退出分屏') : tr('终端与文件分屏'),
        icon: PanelRightOpen,
        run: () => splitPane(isFiles.value ? undefined : t),
      })
    actions.push({
      title: tr('新建终端'),
      detail: 'Ctrl Shift T',
      icon: Terminal,
      run: () => open(t.h, false, true),
    })
  }
  for (const tab of tabs.value) {
    const file = tab.id.startsWith('f')
    actions.push({
      title: tab.h.name + suffix(tab.id, tab.h),
      detail: tr('切换标签') + ' · ' + (file ? 'SFTP' : 'SSH'),
      icon: file ? FolderOpen : Terminal,
      run: () => {
        active.value = tab.id
      },
    })
  }
  actions.push(
    { title: tr('添加主机'), icon: Plus, run: () => edit() },
    {
      title: tr('导入 SSH 配置'),
      icon: FileUp,
      run: () => {
        importing.value = true
      },
    },
    { title: tr('传输任务'), icon: ArrowUpDown, run: () => action('queue') },
    {
      title: folded.value ? tr('显示主机列表') : tr('折叠主机列表'),
      icon: PanelLeft,
      run: () => toggleSidebar(folded.value),
    },
    {
      title: mode.value === 'light' ? tr('深色模式') : tr('浅色模式'),
      icon: mode.value === 'light' ? Moon : Sun,
      run: () => {
        mode.value = mode.value === 'light' ? 'dark' : 'light'
      },
    },
    {
      title: tr('设置'),
      icon: Settings,
      run: () => {
        folded.value = false
        settingsOpen.value = true
      },
    },
  )
  if (tabs.value.length > 1)
    actions.push(
      {
        title: tr('向左移动标签'),
        detail: 'Ctrl Shift PgUp',
        icon: ChevronLeft,
        run: () => switchTab(-1, true),
      },
      {
        title: tr('向右移动标签'),
        detail: 'Ctrl Shift PgDn',
        icon: ChevronRight,
        run: () => switchTab(1, true),
      },
    )
  for (const h of hosts.value)
    actions.push({
      title: tr('连接到 {0}', h.name),
      detail: h.user + '@' + h.address,
      icon: h.pinned ? Pin : Server,
      run: () => open(h),
    })
  return actions
})
function workspaceKeys(e: KeyboardEvent) {
  if (
    e.defaultPrevented ||
    e.isComposing ||
    e.altKey ||
    !(e.ctrlKey || e.metaKey) ||
    busy.value ||
    palette.value ||
    settingsOpen.value ||
    importing.value ||
    editor.value ||
    modal.value ||
    previewTheme.value !== null ||
    document.querySelector('[role=dialog],[role=menu]')
  )
    return
  const key = e.key.toLowerCase()
  let perform: (() => unknown) | undefined
  if (e.shiftKey && key === 'p')
    perform = () => {
      palette.value = true
    }
  else if (e.shiftKey && key === 't' && current.value) perform = () => open(current.value!.h, false, true)
  else if (key === 'tab' && tabs.value.length > 1) perform = () => switchTab(e.shiftKey ? -1 : 1)
  else if (['pageup', 'pagedown'].includes(key) && tabs.value.length > 1)
    perform = () => switchTab(key === 'pageup' ? -1 : 1, e.shiftKey)
  if (!perform) return
  e.preventDefault()
  e.stopPropagation()
  if (!e.repeat) perform()
}
function hostKeys(e: KeyboardEvent) {
  if (palette.value) return
  if (e.key === 'Escape' && outgoing) {
    stopOutbound()
    return
  }
  if (splitTerm.value && (e.target as Element)?.closest('.ks-terminal-pane')) return
  if (
    importing.value ||
    editor.value ||
    settingsOpen.value ||
    modal.value ||
    previewTheme.value !== null ||
    e.isComposing
  )
    return
  if (
    isFiles.value &&
    !e.repeat &&
    !e.ctrlKey &&
    !e.metaKey &&
    !e.altKey &&
    !(e.target instanceof HTMLInputElement) &&
    !(e.target as Element)?.closest('[role=menu], [role=dialog]')
  ) {
    if (e.key === 'F2' && selected.value.length === 1) {
      e.preventDefault()
      action('rename')
      return
    }
    if (e.key === 'Delete' && selected.value.length) {
      e.preventDefault()
      action('remove')
      return
    }
  }
  if (isFiles.value && (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'l') {
    e.preventDefault()
    action('path')
    return
  }
  if (isFiles.value && !(e.target instanceof HTMLInputElement) && (e.ctrlKey || e.metaKey)) {
    const key = e.key.toLowerCase()
    if (['a', 'f'].includes(key)) e.preventDefault()
    if (key === 'v' && windowsDesktop && !e.altKey && !e.shiftKey) {
      e.preventDefault()
      if (!e.repeat) action('paste')
      return
    }
    if (key === 'a') host.value.selected = rows.value.map((x) => x.name)
    if (key === 'f') toggleSearch()
  }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault()
    focusSearch()
  }
  if (e.key === 'Escape') mobileNav.value = false
}

function fileIcon(entry: Entry) {
  if (entry.dir) return Folder
  const ext = entry.name.split('.').pop()
  if (ext === 'py') return FileCode2
  if (ext === 'yaml') return FileSliders
  if (ext === 'csv') return FileSpreadsheet
  if (ext === 'png') return FileImage
  if (ext === 'bin') return File
  return FileText
}

const changeLabels = {
  create: ['新建文件', '创建', '文件已创建'],
  rename: ['重命名', '重命名', '已重命名'],
  duplicate: ['复制到', '复制', '复制完成'],
  move: ['移动到', '移动', '移动完成'],
  remove: ['删除选中项', '永久删除', '已删除'],
  chmod: ['修改权限', '应用权限', '权限已更新'],
} as const
type ChangeKind = keyof typeof changeLabels
const change = ref<{
  kind: ChangeKind
  view: View
  dir: string
  items: Entry[]
  destination: string
  name: string
  mode: string
}>()
function prepareChange(kind: ChangeKind) {
  const view = host.value
  if (
    dual.value &&
    (kind === 'move' || kind === 'duplicate') &&
    (!other.value?.path || other.value.loading || other.value.error)
  )
    return tell('请等待目录加载完成')
  if (hasJob(view)) return tell('请先完成传输')
  const items = kind === 'create' ? [] : view.entries.filter((e) => view.selected.includes(e.name))
  if (items.length !== (kind === 'create' ? 0 : view.selected.length) || (kind !== 'create' && !items.length))
    return tell('请重新选择')
  if (items.some((e) => !e.dir && !e.regular)) return tell('不支持链接或特殊文件')
  const item = items[0]
  const name = item?.name ?? ''
  const mode = [...(item?.mode ?? '').slice(-9)]
    .reduce((m, c) => m * 2 + Number('rwxst'.includes(c)), 0)
    .toString(8)
    .padStart(3, '0')
  change.value = {
    view,
    kind,
    dir: view.path,
    items,
    destination: other.value?.path || view.path,
    name:
      kind === 'duplicate' && (!other.value?.path || other.value.path === view.path)
        ? tr('副本 - {0}', name)
        : name,
    mode,
  }
  show('change')
}
async function submitChange() {
  const c = change.value!
  const { view, dir, kind, items, name, destination, mode } = c
  if (host.value !== view || view.path !== dir || hasJob(view)) throw new Error('目录已变化，请重新选择')
  if (
    (kind === 'create' ||
      kind === 'rename' ||
      ((kind === 'move' || kind === 'duplicate') && items.length === 1)) &&
    (!name.trim() || name === '.' || name === '..' || /[\\/\0\r\n]/.test(name))
  )
    throw new Error('无效的远程文件名')
  if ((kind === 'duplicate' || kind === 'move') && !destination.startsWith('/'))
    throw new Error('请输入绝对路径')
  try {
    await invoke('change_files', {
      id: view.id,
      change: { dir, action: kind === 'duplicate' ? 'copy' : kind, items, name, destination, mode },
    })
  } catch (e) {
    await load(view, dir)
    await refreshPeer(view, destination)
    const reason = String(e)
    throw new Error(
      message(reason) === reason && !/[\u4e00-\u9fff]/.test(reason)
        ? '操作未完成，请检查目录和权限。已完成的更改会保留。'
        : reason,
    )
  }
  await load(view, dir)
  if (
    !view.error &&
    (kind === 'create' ||
      kind === 'rename' ||
      ((kind === 'duplicate' || kind === 'move') && destination === dir && items.length === 1))
  )
    await highlight(view, name)
  await refreshPeer(view, destination)
  tell(changeLabels[kind][2])
}
function show(kind: string) {
  problem.value = ''
  newName.value = ''
  modal.value = kind
}
function closeModal() {
  if (busy.value) return
  change.value = undefined
  if (flow.value) release(flow.value.items)
  flow.value = undefined
  secret.value = ''
  modal.value = ''
  problem.value = ''
}
function edit(h?: Host) {
  resetSecret()
  saved.value = false
  draft.value = h ? { ...h } : fresh()
  if (!h && groups.value.length === 2) draft.value.group = groups.value[0]
  show('host')
}
function group(g = '', remove = false) {
  oldGroup.value = g
  show(remove ? 'deleteGroup' : 'group')
  newName.value = g
}
function manage(h: Host, kind: string) {
  draft.value = { ...h }
  show(kind)
}
let replacing = ''
function restartTab(tab: Tab) {
  separate(tab)
  for (const f of tabs.value)
    if (f.pair === tab.id) {
      f.pair = undefined
      f.follow = false
    }
  tab.cwd = undefined
  tab.id = 't' + crypto.randomUUID()
  tab.ended = ''
  tab.ready = false
  active.value = tab.id
}
async function open(
  h: Host,
  file = false,
  extra = false,
  retry?: Tab,
  credentials?: { secret: string; remember: boolean },
) {
  if (busy.value) return
  if (connected(h)) {
    busy.value = true
    let alive
    try {
      alive = await checkConnection(h)
    } catch (e) {
      tell(e)
      return
    } finally {
      busy.value = false
    }
    if (alive) {
      if (retry?.id.startsWith('f')) await load(retry.h, retry.h.path || '.')
      else if (retry) restartTab(retry)
      else openTab(h, file, extra)
      return
    }
    if (hasJob(h)) return tell('请先核对当前传输状态，再重新连接')
  }
  replacing = retry?.id ?? ''
  wantFiles.value = file
  draft.value = { ...h }
  busy.value = true
  trusted.value = false
  canUseSaved.value = false
  secret.value = credentials?.secret ?? ''
  saved.value = false
  remember.value = !!credentials?.remember
  pin.value = ''
  show('login')
  try {
    const [identity, known, stored] = await invoke<[string, boolean, boolean]>('probe', { id: h.id })
    pin.value = identity
    trusted.value = known
    canUseSaved.value = known && !!stored
    saved.value = canUseSaved.value && !secret.value
    if (known && (saved.value || secret.value || h.auth === 'agent')) {
      busy.value = false
      await submit()
      return
    }
    nextTick(() => secretField.value?.focus())
  } catch (e) {
    resetSecret()
    problem.value = String(e)
  } finally {
    busy.value = false
  }
}
let nextOrdinal = 0
function suffix(id: string, h: Host) {
  const terms = tabs.value.filter((t) => t.h.id === h.id && t.id.startsWith('t'))
  const i = terms.sort((a, b) => a.ordinal - b.ordinal).findIndex((t) => t.id === id)
  return terms.length > 1 && i >= 0 ? ' · ' + (i + 1) : ''
}
const lastTerm = new Map<string, string>()
function existingTab(h: Host, file: boolean) {
  if (!file) {
    const recent = tabs.value.find((t) => t.id === lastTerm.get(h.id) && !t.ended)
    if (recent) return recent
  }
  return tabs.value.find((t) => t.h.id === h.id && t.id.startsWith(file ? 'f' : 't') && !t.ended)
}
function openTab(h: Host, file: boolean, extra = false, prepared = false) {
  if (busy.value && modal.value !== 'login' && !prepared) return
  if (sidebarQuery.value) {
    sidebarQuery.value = ''
    groupOpen[h.group] = true
  }
  focusedHost.value = h.id
  const existing = extra ? undefined : existingTab(h, file)
  if (existing) {
    active.value = existing.id
    mobileNav.value = false
    return
  }
  const id = (file ? 'f' : 't') + crypto.randomUUID()
  const view = reactive({ ...h, ...folderState() })
  const adjacent = tabs.value.findIndex((t) => t.h.id === h.id && t.id === active.value)
  tabs.value.splice(file && adjacent >= 0 ? adjacent + 1 : tabs.value.length, 0, {
    ordinal: ++nextOrdinal,
    id,
    h: view,
    ended: '',
    ready: false,
  })
  active.value = id
  mobileNav.value = false
  if (file && !prepared) void load(view, '.')
}
// Switching views on a live connection needs no network round-trip.
function switchView(h: Host, file: boolean) {
  const peer = existingTab(h, file)
  if (peer && !offline.has(h.id)) active.value = peer.id
  else void open(h, file)
}
function hasJob(h: Host) {
  return queue.value.some((j) => j.owner === h.id)
}
async function closeTabs(h: Host, id?: string) {
  if (busy.value) return
  if ((!id || id.startsWith('f')) && hasJob(h)) {
    action('queue')
    tell('请等待任务结束或取消传输')
    return
  }
  const remaining = tabs.value.filter((t) => (id ? t.id !== id : t.h.id !== h.id))
  const index = tabs.value.findIndex((t) => t.id === active.value)
  if (!remaining.some((t) => t.h.id === h.id)) {
    busy.value = true
    try {
      await invoke('disconnect', { id: h.id })
      lastTerm.delete(h.id)
      offline.delete(h.id)
    } catch (e) {
      tell(e)
      return
    } finally {
      busy.value = false
    }
  }
  const neighbor = twin.value
  for (const t of remaining) {
    if (t.twin && !remaining.some((p) => p.id === t.twin)) separate(t)
    if (t.pair && !remaining.some((p) => p.id === t.pair)) {
      t.pair = undefined
      t.follow = false
    }
  }
  if (!remaining.some((t) => t.id === active.value))
    active.value =
      remaining.find((t) => t === neighbor)?.id ??
      remaining[Math.max(0, index - 1)]?.id ??
      remaining[0]?.id ??
      ''
  tabs.value = remaining
}
function setDirectory(h: View, p: string, items: Entry[], via?: 'past' | 'future') {
  h.request++
  h.error = ''
  h.loading = false
  if (p !== h.path) {
    if (via) h[via].pop()
    if (h.path) {
      if (via === 'past') h.future.push(h.path)
      else h.past.push(h.path)
    }
    if (!via) h.future = []
    h.highlight = ''
    h.path = p
    h.filter = ''
    h.scroll = 0
    h.anchor = ''
    h.selected = []
    const el = lists.get(h)
    if (el) el.scrollTop = 0
  }
  h.entries = items
  h.selected = h.selected.filter((x) => items.some((e) => e.name === x))
}
async function refreshPeer(view: View, destination: string) {
  const peer = other.value
  if (peer && !peer.loading && (peer.path === view.path || peer.path === destination))
    await load(peer, peer.path)
}
async function load(h: View, path: string, via?: 'past' | 'future') {
  const n = ++h.request
  h.loading = true
  h.error = ''
  try {
    const [p, items] = await invoke<[string, Entry[]]>('browse', { id: h.id, path })
    if (n !== h.request) return
    setDirectory(h, p, items, via)
  } catch (e) {
    if (n === h.request) {
      h.error = String(e)
      void checkConnection(h).catch(tell)
      tell(e)
    }
  } finally {
    if (n === h.request) h.loading = false
  }
}
function nav(p: string) {
  if (fileTab.value) fileTab.value.follow = false
  void load(host.value, p)
}
function history(v: 'past' | 'future') {
  if (fileTab.value) fileTab.value.follow = false
  const p = host.value[v].at(-1)
  if (p) void load(host.value, p, v)
}
function menuAction(kind: string) {
  if (kind !== 'path') return action(kind)
  // The menu's focus trap must be gone before we select the inline path.
  const owner = active.value
  requestAnimationFrame(() => {
    if (!modal.value && owner === active.value) action('path')
  })
}
function action(kind: string) {
  if (busy.value) return
  if (kind === 'host') {
    edit()
    return
  }
  if (kind === 'queue') {
    show(kind)
    return
  }
  if (kind === 'refresh') {
    nav(host.value.path || '.')
    return
  }
  if (kind === 'path') {
    pathDraft.value = host.value.path || '/'
    editingPath.value = true
    nextTick(() => paneInput('.ks-path-input input')?.select())
    return
  }
  if (kind === 'hidden') {
    host.value.hidden = !host.value.hidden
    host.value.selected = []
    return
  }
  if (kind === 'copy') {
    void copyPath(selected.value.map((n) => join(host.value.path, n)).join('\n'))
    return
  }
  if (!host.value.path || host.value.loading || host.value.error) {
    tell('请等待目录加载完成')
    return
  }
  if (kind === 'editor') {
    const view = host.value
    if (selected.value.length === 1 && view.entries.some((e) => e.regular && e.name === selected.value[0]))
      editor.value = { view, path: join(view.path, selected.value[0]) }
    return
  }
  if (Object.hasOwn(changeLabels, kind)) return prepareChange(kind as ChangeKind)
  if (['upload', 'folder', 'download', 'paste'].includes(kind)) {
    void choose(kind)
    return
  }
  show(kind)
}
function release(items: { token: string }[]) {
  for (const { token } of items) void invoke('release', { token })
}
async function copyPath(p: string) {
  try {
    await navigator.clipboard.writeText(p)
    tell('路径已复制')
  } catch {
    tell('无法访问剪贴板')
  }
}
const skipExisting = ref(false)
async function preview(h: View, p: string, kind: string, choices: Choice[], entries: Entry[] = []) {
  if (!choices.length) return
  const originalPath = h.path
  const up = kind !== 'download'
  if (!up && entries.length !== choices.length) {
    release(choices)
    tell('请缩小选择范围')
    return
  }
  const items = choices.map((c, i) => (up ? c : { ...entries[i], token: c.token }))
  busy.value = true
  try {
    const existing = up
      ? (await invoke<[string, Entry[]]>('browse', { id: h.id, path: p }))[1]
      : await invoke<Existing[]>('conflicts', { token: choices[0].token, names: items.map((x) => x.name) })
    if (modal.value || host.value !== h || h.path !== originalPath) throw new Error('目标已切换，请重新选择')
    skipExisting.value = false
    flow.value = { existing, h, p, up, items, destination: up ? undefined : choices[0].name }
    show(kind)
  } catch (e) {
    release(choices)
    tell(e)
  } finally {
    busy.value = false
  }
}
// Pointer capture keeps the file selection in this webview while the mouse travels outside.
let outgoing:
  | {
      pointer: number
      row: HTMLElement
      startX: number
      startY: number
      view: View
      entry: Entry
      path: string
      request: number
    }
  | undefined
const dragging = ref(0)
let ignoreClick = false
function startOutbound(event: PointerEvent, entry: Entry) {
  ignoreClick = false
  const view = host.value
  if (
    !windowsDesktop ||
    event.pointerType !== 'mouse' ||
    event.button !== 0 ||
    busy.value ||
    modal.value ||
    view.loading ||
    view.error ||
    !view.path
  )
    return
  const row = event.currentTarget as HTMLElement
  row.setPointerCapture(event.pointerId)
  outgoing = {
    pointer: event.pointerId,
    row,
    startX: event.clientX,
    startY: event.clientY,
    view,
    entry,
    path: view.path,
    request: view.request,
  }
}
function stopOutbound() {
  const current = outgoing
  outgoing = undefined
  if (dragging.value) ignoreClick = true
  dragging.value = 0
  if (current?.row.hasPointerCapture(current.pointer)) current.row.releasePointerCapture(current.pointer)
}
function moveOutbound(e: PointerEvent) {
  const d = outgoing
  if (!d || d.pointer !== e.pointerId) return
  if (!(e.buttons & 1) || d.view !== host.value || d.request !== d.view.request || modal.value || busy.value)
    return stopOutbound()
  if (dragging.value || Math.hypot(e.clientX - d.startX, e.clientY - d.startY) < 6) return
  if (!d.view.selected.includes(d.entry.name)) d.view.selected = [d.entry.name]
  dragging.value = d.view.selected.length
}
function finishOutbound(e: PointerEvent) {
  const d = outgoing
  if (!d || d.pointer !== e.pointerId) return
  const outside = e.clientX < 0 || e.clientY < 0 || e.clientX >= innerWidth || e.clientY >= innerHeight
  const download =
    dragging.value &&
    outside &&
    d.view === host.value &&
    d.path === d.view.path &&
    d.request === d.view.request &&
    !modal.value
  stopOutbound()
  if (download) void choose('download', true)
}
async function copyLocal(job: Job) {
  try {
    await invoke('copy_downloads', { tokens: [job.entries[0].token] })
    tell('已复制文件，可在资源管理器粘贴')
  } catch (e) {
    problem.value = String(e)
  }
}
async function choose(kind: string, external = false) {
  if (busy.value) return
  const h = host.value,
    p = h.path,
    entries = h.entries.filter((x) => h.selected.includes(x.name))
  if (kind === 'download' && entries.some((e) => !e.dir && !e.regular)) {
    tell('不支持链接和特殊文件')
    return
  }
  busy.value = true
  try {
    const choices = await invoke<Choice[]>(
      external ? 'drop_target' : kind === 'paste' ? 'paste_files' : 'choose',
      { kind, count: entries.length },
    )
    if (modal.value || h !== host.value || h.path !== p) {
      release(choices)
      tell('目录已变化，请重新选择')
      return
    }
    await preview(h, p, kind, choices, entries)
  } catch (e) {
    tell(e)
  } finally {
    busy.value = false
  }
}
const planned = computed(() => (flow.value ? planItems(flow.value, skipExisting.value) : []))
const failed = computed(() => jobs.value.filter((j) => j.state === '失败'))
const summary = computed(() =>
  ['已完成', '已跳过', '失败', '结果待核对', '已取消']
    .map((state) => [state, jobs.value.filter((j) => j.state === state).length])
    .filter(([, n]) => n)
    .map(([s, n]) => message(String(s)) + ' ' + n)
    .join(' · '),
)
function enqueue() {
  const f = flow.value!
  for (const entry of planned.value) {
    if (entry.skipped) release([entry])
    jobs.value.push({
      id: crypto.randomUUID(),
      host: f.h.user + '@' + f.h.name,
      owner: f.h.id,
      revision: f.h.revision,
      upload: f.up,
      path: f.p,
      destination: f.destination,
      entries: [entry],
      skip: skipExisting.value,
      state: entry.skipped ? '已跳过' : '排队中',
      bytes: 0,
      total: entry.size || 0,
      speed: 0,
      progress: 0,
      message: '',
    })
  }
  flow.value = undefined
  void pump()
}
function retry(items: Job[]) {
  problem.value = ''
  for (const j of items) {
    const h = hosts.value.find((x) => x.id === j.owner)
    if (!h || !canRetry(j, h) || !connected(h) || offline.has(j.owner)) {
      problem.value = '请先重新连接原主机。主机配置变更时需重新选择文件。'
      continue
    }
    Object.assign(j, { state: '排队中', message: '', progress: 0, bytes: 0, speed: 0 })
  }
  void pump()
}
function clearDone() {
  jobs.value = jobs.value.filter((j) => {
    if (pending(j) || j.state === '失败' || j.state === '结果待核对') return true
    release(j.entries)
    return false
  })
}
const parallel = ref(2)
function saveLayout() {
  if (loaded)
    invoke('save_layout', {
      layout: { ratio: ratio.value, folded: folded.value, parallel: parallel.value },
    }).catch(tell)
}
function setRatio(value: number) {
  ratio.value = Math.min(68, Math.max(32, value))
  saveLayout()
}
watch([folded, parallel], saveLayout, { flush: 'sync' })
const running = new Set<string>()
watch(parallel, pump)
function pump() {
  for (;;) {
    const j = nextJob(jobs.value, running, parallel.value)
    if (!j) return
    running.add(j.owner)
    void execute(j).finally(() => {
      running.delete(j.owner)
      pump()
    })
  }
}
async function execute(j: Job) {
  j.state = '传输中'
  const attempt = crypto.randomUUID()
  j.id = attempt
  let at = performance.now()
  const progress = new Channel<[number, number, string]>()
  progress.onmessage = ([n, t, phase]) => {
    if (j.id !== attempt || !pending(j) || j.state === '正在取消') return
    if (phase === 'paused' || phase === 'checking' || phase === 'running') {
      j.state = phase === 'paused' ? '已暂停' : phase === 'checking' ? '正在校验' : '传输中'
      j.speed = 0
      at = performance.now()
      return
    }
    const now = performance.now()
    const elapsed = Math.max(now - at, 1)
    j.speed = Math.round((Math.max(0, n - j.bytes) * 1000) / elapsed)
    at = now
    j.bytes = n
    j.total = t
    j.progress = t ? Math.min(99, Math.floor((n / t) * 100)) : 0
  }
  const { name, token } = j.entries[0]
  try {
    const result = await invoke<{ name: string; count: number; skipped: boolean }>('transfer', {
      req: { id: j.owner, token, dir: j.path, name, skip: j.skip },
      progress,
    })
    if (result.skipped) {
      j.state = '已跳过'
      return
    }
    j.actual = result.name
    j.count = result.count
    j.progress = 100
    j.state = '已完成'
    if (!modal.value) tell((j.upload ? tr('上传完成') : tr('下载完成')) + ' · ' + result.name)
    const page = tabs.value.find((t) => t.h.id === j.owner && t.id.startsWith('f'))
    if (j.upload && page)
      for (const h of views(page)) {
        if (h.path === j.path && !h.loading) {
          h.highlight = result.name
          await load(h, h.path)
        }
      }
  } catch (e) {
    j.message = String(e)
    j.state = j.message.includes('核对') ? '结果待核对' : j.message.includes('取消') ? '已取消' : '失败'
    if (j.state !== '失败') release(j.entries)
    tell(j.message)
  }
}
async function controlJob(j: Job, action: 'pause' | 'resume' | 'cancel') {
  if (j.state === '排队中' || j.state === '已挂起') {
    if (action === 'cancel') {
      release(j.entries)
      j.state = '已取消'
    } else if (action === 'pause') j.state = '已挂起'
    else {
      j.state = '排队中'
      pump()
    }
    return
  }
  const before = j.state
  const next = action === 'cancel' ? '正在取消' : action === 'pause' ? '正在暂停' : '正在校验'
  j.state = next
  try {
    await invoke('control_transfer', { token: j.entries[0].token, action })
  } catch (e) {
    if (j.state === next) {
      j.state = before
      tell(e)
    }
  }
}
async function reveal(j: Job) {
  try {
    await invoke('reveal', { token: j.entries[0].token })
  } catch (e) {
    problem.value = String(e)
  }
}
async function locate(j: Job) {
  const h = hosts.value.find((x) => x.id === j.owner)
  if (!h || !connected(h) || h.revision !== j.revision || offline.has(h.id)) {
    tell('请先连接原主机')
    return
  }
  closeModal()
  openTab(h, true)
  const view = host.value
  await load(view, j.path)
  view.filter = ''
  if (!view.error && view.path === j.path) await highlight(view, j.upload ? j.actual! : j.entries[0].name)
}
async function highlight(view: View, name: string) {
  if (!view.entries.some((e) => e.name === name)) return tell('未找到该文件')
  view.filter = ''
  if (name.startsWith('.')) view.hidden = true
  view.selected = [name]
  await nextTick()
  if (host.value === view)
    Array.from(lists.get(view)?.querySelectorAll<HTMLElement>('[data-file]') ?? [])
      .find((el) => el.dataset.file === name)
      ?.scrollIntoView({ block: 'center' })
}
function leavePath(e: Event) {
  if (editingPath.value && e.target instanceof Element && !e.target.closest('.ks-path-input'))
    editingPath.value = false
}
function focusForm(e: Event) {
  const first = (e.target as HTMLElement).querySelector<HTMLInputElement>('input:not([type=checkbox])')
  if (first && !first.disabled) {
    e.preventDefault()
    first.focus()
  }
}
async function submitPath() {
  if (busy.value) return
  if (fileTab.value) fileTab.value.follow = false
  busy.value = true
  try {
    await jump(host.value, pathDraft.value)
    editingPath.value = false
  } catch (e) {
    tell(e)
    paneInput('.ks-path-input input')?.select()
  } finally {
    busy.value = false
  }
}
async function jump(h: Host, path: string) {
  if (!path.startsWith('/') || /[\r\n\0]/.test(path)) throw new Error('请使用单行远程绝对路径')
  const origin = active.value
  const initial = host.value
  const request = initial.request
  const stale = () =>
    host.value !== initial ||
    host.value.id !== h.id ||
    active.value !== origin ||
    host.value.request !== request
  const [dir, name] = await invoke<[string, string]>('resolve_remote', { id: h.id, path })
  if (stale()) return
  const [p, items] = await invoke<[string, Entry[]]>('browse', { id: h.id, path: dir })
  if (stale()) return
  if (name && !items.some((e) => e.name === name)) throw new Error('未找到目标，已保留当前目录')
  const page = tabs.value.find((t) => t.h.id === h.id && t.id.startsWith('f'))
  if (!page) {
    openTab(h, true, true, true)
  } else active.value = page.id
  const v = host.value
  setDirectory(v, p, items)
  v.filter = ''
  v.selected = []
  if (name) await highlight(v, name)
}
async function fromTerminal(h: Host, p: string) {
  if (busy.value) return
  if (fileTab.value) fileTab.value.follow = false
  try {
    await jump(h, p)
  } catch {
    tell('无法定位该路径，请核对当前主机和目录')
  }
}
const titles: Record<string, string> = {
  host: '添加主机',
  group: '分组管理',
  deleteGroup: '删除分组',
  login: '连接主机',
  delete: '删除主机',
  reset: '重置信任',
  forget: '删除登录信息',
  mkdir: '新建文件夹',
  upload: '上传文件',
  folder: '上传文件夹',
  drop: '拖放上传',
  paste: '粘贴文件上传',
  download: '下载到本机',
  queue: '传输任务',
  details: '文件属性',
}
const submitLabel = computed(() => {
  if (busy.value) return tr('处理中…')
  if (change.value) return tr(changeLabels[change.value.kind][1])
  switch (modal.value) {
    case 'host':
      return tr('保存')
    case 'group':
      return oldGroup.value ? tr('重命名') : tr('创建')
    case 'login':
      if (draft.value.auth === 'key' && !draft.value.keyPath)
        return trusted.value ? tr('选择私钥并连接') : tr('信任并选择私钥')
      return trusted.value ? tr('连接') : tr('信任并连接')
    case 'mkdir':
      return tr('创建')
    case 'reset':
      return tr('重置信任')
    case 'deleteGroup':
    case 'delete':
    case 'forget':
      return tr('删除')
    default:
      return flow.value?.up ? tr('上传') : tr('下载')
  }
})
async function submit(andConnect = false) {
  if (busy.value || (modal.value === 'login' && !pin.value)) return
  busy.value = true
  problem.value = ''
  const h = draft.value,
    kind = modal.value
  try {
    if (kind === 'host') {
      const target = destination(h.address)
      if (!target) throw new Error('请填写正确的主机地址和端口')
      h.address = target.address
      if (target.port) h.port = target.port
      if (target.user) h.user = target.user
      if (h.auth === 'agent' && !h.agentId) throw new Error('请选择 SSH Agent 密钥')
      if (!h.name.trim()) h.name = endpoint(h)
      if (
        !h.name.trim() ||
        !h.address.trim() ||
        !h.user.trim() ||
        !Number.isInteger(h.port) ||
        h.port < 1 ||
        h.port > 65535
      )
        throw new Error('请填写主机、地址、有效端口和用户名')
      const id = await invoke<string>('save_host', {
        host: {
          ...h,
          keyPath: h.auth === 'key' ? h.keyPath : null,
          agentId: h.auth === 'agent' ? h.agentId : null,
          agentLabel: h.auth === 'agent' ? h.agentLabel : null,
        },
      })
      await reload()
      sidebarQuery.value = ''
      groupOpen[h.group] = true
      focusedHost.value = id
      if (andConnect || secret.value) {
        busy.value = false
        await open(
          hosts.value.find((v) => v.id === id)!,
          false,
          false,
          undefined,
          { secret: secret.value, remember: remember.value },
        )
        return
      }
    } else if (kind === 'group' || kind === 'deleteGroup') {
      if (kind === 'group' && !newName.value.trim()) throw new Error('请输入分组名称')
      await invoke('edit_group', {
        old: oldGroup.value,
        new: kind === 'deleteGroup' ? '' : newName.value.trim(),
      })
      await reload()
    } else if (kind === 'login') {
      const login = {
        id: h.id,
        revision: h.revision,
        pin: pin.value,
        secret: secret.value,
        saved: saved.value,
        remember: remember.value,
        accept: !trusted.value,
      }
      secret.value = ''
      const warning = await invoke<string>('connect', { login })
      const profile = hosts.value.find((v) => v.id === h.id)
      if (profile) profile.lastUsed = Date.now()
      offline.delete(h.id)
      if (warning) tell(warning)
      const retry = tabs.value.find((t) => t.id === replacing && t.h.id === h.id)
      for (const tab of tabs.value.filter((t) => t.h.id === h.id)) {
        if (tab.id.startsWith('f')) {
          tab.follow = false
          for (const h of views(tab)) {
            h.selected = []
            void load(h, h.path || '.')
          }
        } else tab.ended ||= '旧连接已结束'
      }
      if (retry?.id.startsWith('t')) restartTab(retry)
      else openTab(h, wantFiles.value)
    } else if (kind === 'change') {
      await submitChange()
      change.value = undefined
    } else if (kind === 'mkdir') {
      const target = host.value
      await invoke('mkdir', { id: target.id, dir: target.path, name: newName.value.trim() })
      await load(target, target.path)
      await refreshPeer(target, target.path)
    } else if (flow.value) {
      enqueue()
    } else if (['reset', 'delete', 'forget'].includes(kind)) {
      await invoke('manage', { id: h.id, action: kind })
      await reload()
      tell(kind === 'reset' ? '已重置信任' : kind === 'delete' ? '主机已删除' : '登录信息已删除')
    }
    modal.value = ''
  } catch (e) {
    problem.value = String(e)
    if (kind === 'login' && problem.value === '认证未通过' && h.auth === 'password')
      problem.value = '认证失败，请检查用户名和密码'
    saved.value = false
  } finally {
    busy.value = false
  }
}
watch(active, () => {
  syncEpoch++
  stopOutbound()
  dropPath.value = ''
  focusedHost.value = host.value.id
  editingPath.value = false
  if (active.value.startsWith('t')) lastTerm.set(host.value.id, active.value)
  searchShown.value = !!host.value.filter
  nextTick(() => {
    showActiveTab()
  })
})
const dragCount = ref(0)
let incoming: { tab: string; snapshots: Map<View, number> } | undefined
watch(
  [splitTerm, () => splitTerm.value?.cwd, () => fileTab.value?.follow, () => host.value.loading, modal, busy],
  (_, __, cleanup) => {
    const t = splitTerm.value,
      view = host.value
    if (
      !t?.cwd ||
      t.ended ||
      !fileTab.value?.follow ||
      view.loading ||
      modal.value ||
      busy.value ||
      t.cwd === view.path
    )
      return
    const path = t.cwd,
      request = view.request
    const timer = setTimeout(() => {
      if (request === view.request && !editingPath.value && !incoming && !outgoing)
        void syncFolder(view, path, t)
    }, 150)
    cleanup(() => clearTimeout(timer))
  },
)
let off: UnlistenFn[] = []
onMounted(async () => {
  // The overflow button itself changes the available tab width. Mutate on the next frame.
  let frame = 0
  const sizing = new ResizeObserver(() => {
    cancelAnimationFrame(frame)
    frame = requestAnimationFrame(() => {
      const strip = tabScroll.value
      if (!strip) return
      clippedTabs.value = strip.scrollWidth > strip.clientWidth
      showActiveTab()
    })
  })
  if (tabScroll.value && tabStrip.value) {
    sizing.observe(tabScroll.value)
    sizing.observe(tabStrip.value)
  }
  off.push(() => {
    cancelAnimationFrame(frame)
    sizing.disconnect()
  })
  window.addEventListener('keydown', workspaceKeys, true)
  window.addEventListener('keydown', hostKeys)
  try {
    await reload()
    off.push(
      await listen('ease-leave', () => {
        incoming = undefined
        dropPath.value = ''
      }),
    )
    off.push(
      await listen<number>('ease-enter', ({ payload }) => {
        incoming = {
          tab: active.value,
          snapshots: new Map(panels.value.map(({ view }) => [view, view.request])),
        }
        dragCount.value = payload
      }),
    )
    off.push(
      await listen<[number, number, { Ok?: Choice[]; Err?: string } | null]>(
        'ease-drag',
        ({ payload: [x, y, data] }) => {
          const el = document.elementFromPoint(x, y)
          const pane = el?.closest<HTMLElement>('.ks-file-pane')
          if (pane && !busy.value && !modal.value) choosePane(Number(pane.dataset.pane))
          const h = host.value
          const stale = incoming && (incoming.tab !== active.value || incoming.snapshots.get(h) !== h.request)
          if (data) incoming = undefined
          if (
            stale ||
            palette.value ||
            settingsOpen.value ||
            importing.value ||
            editor.value ||
            busy.value ||
            modal.value ||
            previewTheme.value !== null ||
            !isFiles.value ||
            h.loading ||
            h.error ||
            !h.path ||
            !el?.closest('.ks-columnarea')
          ) {
            dropPath.value = ''
            if (data?.Ok) release(data.Ok)
            return
          }
          const n = el.closest<HTMLElement>('[data-file]')?.dataset.file
          const p = n && h.entries.some((e) => e.dir && e.name === n) ? join(h.path, n) : h.path
          dropPath.value = data ? '' : p
          if (data?.Err) tell(data.Err)
          if (data?.Ok) preview(h, p, 'drop', data.Ok)
        },
      ),
    )
  } catch (e) {
    tell(e)
  }
})
onBeforeUnmount(() => {
  stopOutbound()
  off.forEach((fn) => fn())
  window.removeEventListener('keydown', workspaceKeys, true)
  window.removeEventListener('keydown', hostKeys)
  clearTimeout(toastTimer)
})
</script>
<template>
  <TabsRoot
    :model-value="active"
    @update:model-value="active = String($event)"
    :unmount-on-hide="false"
    class="ks-app"
    :class="{ compact, folded, 'nav-open': mobileNav, 'custom-frame': customFrame }"
    aria-label="EaseShell"
    @pointerdown.capture="leavePath"
    @focusin="leavePath"
    @dragover.prevent
    @drop.prevent="dropPath = ''"
  >
    <header class="ks-titlebar">
      <div class="ks-brand">
        <div v-if="customFrame" class="ks-wordmark" data-tauri-drag-region>
          <img :src="logo" width="18" height="18" alt="" draggable="false" />EaseShell
        </div>
        <span v-else>{{ tr('工作区') }}</span>
        <button
          class="ico"
          :aria-label="tr('折叠主机列表')"
          :title="tr('折叠主机列表')"
          @click="toggleSidebar(false)"
        >
          <PanelLeftClose />
        </button>
      </div>
      <div class="ks-tabbar" :data-tauri-drag-region="customFrame || undefined">
        <button class="ico ks-show" :aria-label="tr('显示主机列表')" @click="toggleSidebar(true)">
          <PanelLeft />
        </button>

        <div class="ks-scroll" ref="tabScroll" @wheel="scrollTabs">
          <div class="ks-strip" ref="tabStrip">
            <TabsList class="ks-tabs" :aria-label="tr('会话标签')">
              <div
                class="ks-tab"
                v-for="{ id, h } in tabs"
                :key="id"
                :class="{ chosen: id === active, paired: id === splitTerm?.id || id === twin?.id }"
                :title="
                  h.name +
                  suffix(id, h) +
                  (id[0] === 'f' ? ' · SFTP' : ' · SSH') +
                  '  ' +
                  h.user +
                  '@' +
                  h.address
                "
                @auxclick.middle.prevent="closeTabs(h, id)"
              >
                <TabsTrigger :value="id" class="ks-tab-trigger" @keydown.delete="closeTabs(h, id)">
                  <component :is="id[0] === 'f' ? FolderOpen : Terminal" />
                  <span>{{ h.name }}{{ suffix(id, h) }}</span>
                  <i v-if="id[0] === 'f' && queue.some((j) => j.owner === h.id)" class="ks-live"></i>
                </TabsTrigger>
                <button
                  class="ks-close"
                  :aria-label="
                    id[0] === 'f'
                      ? tr('关闭 {0} 文件', h.name + suffix(id, h))
                      : tr('关闭 {0} 终端', h.name + suffix(id, h))
                  "
                  @click="closeTabs(h, id)"
                >
                  <X />
                </button>
              </div>
            </TabsList>
          </div>
        </div>
        <DropdownMenuRoot v-if="clippedTabs">
          <DropdownMenuTrigger class="ico" :title="tr('所有会话')" :aria-label="tr('所有会话')"
            ><ChevronDown
          /></DropdownMenuTrigger>
          <DropdownMenuPortal
            ><DropdownMenuContent class="ks-pop" align="end" :side-offset="5">
              <DropdownMenuItem
                v-for="{ id, h } in tabs"
                :key="id"
                :class="{ 'active-item': id === active }"
                @select="active = id"
              >
                <component :is="id[0] === 'f' ? FolderOpen : Terminal" />{{ h.name }}{{ suffix(id, h) }}
              </DropdownMenuItem>
            </DropdownMenuContent></DropdownMenuPortal
          >
        </DropdownMenuRoot>
        <DropdownMenuRoot v-if="tabs.length">
          <DropdownMenuTrigger class="ico" :aria-label="tr('打开会话')" :title="tr('打开会话')"
            ><Plus
          /></DropdownMenuTrigger>
          <DropdownMenuPortal
            ><DropdownMenuContent class="ks-pop" :side-offset="6" :collision-padding="10">
              <DropdownMenuItem v-for="h in hosts" :key="h.id" @select="open(h, false, true)"
                ><Terminal />{{ h.name }}</DropdownMenuItem
              >
              <DropdownMenuItem @select="action('host')"><Plus />{{ tr('添加主机') }}</DropdownMenuItem>
            </DropdownMenuContent></DropdownMenuPortal
          >
        </DropdownMenuRoot>
        <div class="ks-grip" :data-tauri-drag-region="customFrame || undefined"></div>
        <button
          class="ico ks-palette"
          :disabled="busy"
          :title="tr('命令面板') + '  Ctrl+Shift+P'"
          :aria-label="tr('命令面板')"
          @click="palette = true"
        >
          <SquareTerminal />
        </button>
        <button class="ico ks-quickqueue" :aria-label="tr('打开传输任务')" @click="action('queue')">
          <ArrowUpDown />
        </button>
        <WindowControls v-if="customFrame" @notice="tell" />
      </div>
    </header>
    <button
      v-if="mobileNav"
      :aria-label="tr('收起主机')"
      class="ks-backdrop"
      @click="mobileNav = false"
    ></button>
    <aside class="ks-nav">
      <label class="ks-lookup"
        ><Search /><input
          v-model="sidebarQuery"
          ref="sidebarSearch"
          @keydown="searchKeys"
          :placeholder="tr('搜索主机')"
          :aria-label="tr('搜索主机')" /><kbd v-if="!sidebarQuery">Ctrl K</kbd
        ><button v-else :aria-label="tr('清空主机搜索')" @click="sidebarQuery = ''"><X /></button
      ></label>
      <div class="ks-section">
        <b
          >{{ tr('我的主机') }} <small v-if="hosts.length">{{ hosts.length }}</small></b
        >
        <button
          class="ico"
          :title="tr('导入 SSH 配置')"
          :aria-label="tr('导入 SSH 配置')"
          @click="importing = true"
        >
          <FileUp />
        </button>
        <button class="ico" :aria-label="tr('新建分组')" :title="tr('新建分组')" @click="group()">
          <FolderPlus />
        </button>
        <button class="ico" :aria-label="tr('添加主机')" :title="tr('添加主机')" @click="action('host')">
          <Plus />
        </button>
        <button class="ico mobile-hide" :aria-label="tr('收起主机列表')" @click="mobileNav = false">
          <PanelLeftClose />
        </button>
      </div>
      <div class="ks-hosts">
        <template v-for="g in groups" :key="g">
          <CollapsibleRoot
            v-if="matches(g).length || (g && !sidebarQuery)"
            :open="!!sidebarQuery || groupOpen[g]"
            @update:open="groupOpen[g] = $event"
          >
            <div class="group-row">
              <CollapsibleTrigger class="ks-group"
                ><ChevronRight />{{ g || tr('未分组')
                }}<span>{{ matches(g).length }}</span></CollapsibleTrigger
              ><DropdownMenuRoot v-if="g"
                ><DropdownMenuTrigger class="ico" :aria-label="tr('{0} 分组菜单', g)"
                  ><Ellipsis /></DropdownMenuTrigger
                ><DropdownMenuPortal
                  ><DropdownMenuContent class="ks-pop"
                    ><DropdownMenuItem @select="group(g)">{{ tr('重命名') }}</DropdownMenuItem
                    ><DropdownMenuItem @select="group(g, true)">{{
                      tr('删除分组')
                    }}</DropdownMenuItem></DropdownMenuContent
                  ></DropdownMenuPortal
                ></DropdownMenuRoot
              >
            </div>
            <CollapsibleContent>
              <ContextMenuRoot v-for="h in matches(g)" :key="h.id">
                <ContextMenuTrigger as-child>
                  <div
                    class="ks-server"
                    :class="{ current: firstResult ? firstResult.id === h.id : focusedHost === h.id }"
                  >
                    <button
                      class="ks-name"
                      :title="tr('{0} · 双击打开终端', h.address)"
                      @click="focusedHost = h.id"
                      @dblclick="open(h)"
                      @keydown.enter.prevent="open(h)"
                    >
                      <component
                        :is="
                          h.pinned
                            ? Pin
                            : h.name.startsWith('gpu')
                              ? Cpu
                              : h.name.includes('nas')
                                ? Database
                                : Server
                        "
                      /><span>{{ h.name }}</span
                      ><small v-if="h.production" class="production">{{ tr('生产') }}</small>
                      <i
                        v-if="connected(h) && !offline.has(h.id)"
                        class="ks-live"
                        :aria-label="tr('已连接')"
                      ></i>
                    </button>
                    <button
                      class="ico ks-browse"
                      :aria-label="tr('打开 {0} 文件', h.name)"
                      :title="tr('打开文件')"
                      @click="open(h, true)"
                    >
                      <FolderOpen />
                    </button>
                  </div>
                </ContextMenuTrigger>
                <ContextMenuPortal
                  ><ContextMenuContent class="ks-pop" :collision-padding="10">
                    <ContextMenuItem @select="open(h)"><Terminal />{{ tr('打开终端') }}</ContextMenuItem>
                    <ContextMenuItem @select="open(h, true)"
                      ><FolderOpen />{{ tr('打开文件') }}</ContextMenuItem
                    >
                    <ContextMenuItem v-if="connected(h)" @select="open(h, false, true)"
                      ><Plus />{{ tr('新建终端') }}</ContextMenuItem
                    >
                    <ContextMenuItem v-if="connected(h)" @select="closeTabs(h)"
                      ><Unplug />{{ tr('断开连接') }}</ContextMenuItem
                    >
                    <ContextMenuItem @select="pinHost(h)"
                      ><component :is="h.pinned ? PinOff : Pin" />{{
                        h.pinned ? tr('取消置顶') : tr('置顶主机')
                      }}</ContextMenuItem
                    >
                    <ContextMenuItem @select="cloneProfile(h)"
                      ><Files />{{ tr('复制主机配置') }}</ContextMenuItem
                    >
                    <ContextMenuItem @select="copySsh(h)"><Copy />{{ tr('复制 SSH 命令') }}</ContextMenuItem>
                    <ContextMenuItem @select="edit(h)"><Pencil />{{ tr('编辑主机') }}</ContextMenuItem>
                    <ContextMenuItem @select="manage(h, 'reset')"
                      ><ShieldCheck />{{ tr('重置信任') }}</ContextMenuItem
                    >
                    <ContextMenuItem v-if="vault" @select="manage(h, 'forget')"
                      ><KeyRound />{{ tr('删除登录信息') }}</ContextMenuItem
                    >
                    <ContextMenuItem @select="manage(h, 'delete')"
                      ><Trash2 />{{ tr('删除主机') }}</ContextMenuItem
                    >
                  </ContextMenuContent></ContextMenuPortal
                >
              </ContextMenuRoot>
            </CollapsibleContent>
          </CollapsibleRoot>
        </template>
        <p v-if="sidebarQuery.trim() && !firstResult" class="ks-empty">{{ tr('未找到主机') }}</p>
        <div v-if="firstResult" class="ks-hints">{{ tr('Enter 终端　Shift+Enter 文件') }}</div>
      </div>
      <div class="ks-bottom">
        <button
          class="ks-transfer"
          :aria-label="tr('传输任务')"
          :title="tr('传输任务')"
          @click="action('queue')"
        >
          <ArrowUpDown /><span class="ks-transfer-label">{{ tr('传输') }}</span
          ><span v-if="queue.length" class="ks-count">{{ queue.length }}</span>
        </button>
        <div class="ks-settings">
          <ThemePicker
            v-if="(isFiles && !splitTerm) || !active"
            v-model="terminalTheme"
            :dark="mode === 'dark'"
            @preview="previewTheme = $event"
          />
          <button
            class="ico"
            :aria-label="compact ? tr('标准模式') : tr('紧凑模式')"
            :title="compact ? tr('标准模式') : tr('紧凑模式')"
            @click="compact = !compact"
          >
            <component :is="compact ? Rows3 : List" />
          </button>
          <button
            class="ico"
            :aria-label="mode === 'light' ? tr('深色模式') : tr('浅色模式')"
            :title="mode === 'light' ? tr('深色模式') : tr('浅色模式')"
            @click="mode = mode === 'light' ? 'dark' : 'light'"
          >
            <component :is="mode === 'light' ? Moon : Sun" />
          </button>
          <Preferences v-model:open="settingsOpen" :terminal="!!active && (!isFiles || !!splitTerm)" />
        </div>
      </div>
    </aside>

    <main class="ks-main" :class="{ divided, dual }" :style="{ '--ratio': ratio + '%' }">
      <div v-if="!tabs.length" class="start">
        <div v-if="!hosts.length" class="first-run">
          <h2>{{ tr('连接第一台主机') }}</h2>
          <div class="launch-spacer"></div>
          <button class="ks-btn main" @click="edit()"><Plus />{{ tr('添加主机') }}</button>
          <button class="ks-btn" @click="importing = true"><FileUp />{{ tr('导入 SSH 配置') }}</button>
        </div>
        <div class="launcher" v-else>
          <div class="launcher-head">
            <h2>{{ tr('快速连接') }}</h2>
            <button @click="edit()"><Plus />{{ tr('添加主机') }}</button>
          </div>
          <div class="recent" v-for="h in recentHosts" :key="h.id">
            <button @click="open(h)" :title="tr('打开 {0} 终端', h.name)">
              <component :is="h.pinned ? Pin : Server" /><strong>{{ h.name }}</strong
              ><small>{{ h.user }}@{{ h.address }}</small></button
            ><button :title="tr('打开文件')" @click="open(h, true)"><FolderOpen />{{ tr('文件') }}</button>
          </div>
          <button class="launch-action" @click="focusSearch">
            <Search />{{ tr('搜索全部主机') }}<kbd>Ctrl K</kbd>
          </button>
        </div>
      </div>
      <div
        v-for="t in tabs.filter((x) => x.id[0] === 't')"
        v-show="visibleTerm(t)"
        :key="t.id"
        class="ks-view ks-terminal-pane"
        :class="{ 'twin-right': !!twin && t.rightTerm, 'twin-focused': !!twin && active === t.id }"
        @focusin="focusPane(t)"
        @pointerdown.capture="focusPane(t)"
      >
        <TerminalPane
          :tab="t.id"
          :id="t.h.id"
          :visible="visibleTerm(t)"
          :name="t.h.name"
          :dark="mode === 'dark'"
          :scheme-id="visibleTerm(t) && previewTheme ? previewTheme : terminalTheme"
          :passive="twin === t"
          :blocked="palette || importing || !!editor || settingsOpen || !!modal || previewTheme !== null"
          :address="'ssh://' + t.h.user + '@' + t.h.address + ':' + t.h.port"
          @directory="receiveDirectory(t, $event)"
          @locate="fromTerminal(t.h, $event)"
          @notice="tell"
          @ready="t.ready = true"
          @ended="terminalEnded(t, $event)"
        >
          <template #scheme>
            <ThemePicker
              v-if="visibleTerm(t)"
              terminal
              v-model="terminalTheme"
              :dark="mode === 'dark'"
              @preview="previewTheme = $event"
            />
          </template>
          <button
            v-if="splitTerm !== t"
            class="ico"
            :aria-label="twin ? tr('拆分为独立标签') : tr('并排打开新终端')"
            :title="twin ? tr('拆分为独立标签') : tr('并排打开新终端')"
            :disabled="busy || (!twin && (!t.ready || !!t.ended))"
            @click="twin ? separate(t) : splitTerminal(t)"
          >
            <component :is="twin ? PanelRightClose : Columns2" />
          </button>
          <button
            v-if="!twin"
            class="ico"
            :title="splitTerm === t ? tr('退出分屏') : tr('终端与文件分屏')"
            :aria-label="splitTerm === t ? tr('退出分屏') : tr('终端与文件分屏')"
            :disabled="busy || (!!t.ended && !splitTerm)"
            @click="splitTerm === t ? (singlePane(), (active = t.id)) : splitPane(t)"
          >
            <component :is="splitTerm === t ? PanelRightClose : PanelRightOpen" />
          </button>
          <button
            v-if="splitTerm !== t"
            class="ks-btn"
            :class="{ 'compact-open': !!twin }"
            :title="tr('打开文件')"
            :aria-label="tr('打开文件')"
            :disabled="busy"
            @click="switchView(t.h, true)"
          >
            <FolderOpen /><span v-if="!twin">{{ tr('打开文件') }}</span>
          </button>
        </TerminalPane>
        <div class="ks-status">
          <span class="ks-user"
            ><i v-if="t.ready && !t.ended" class="ks-live" />{{
              offline.has(t.h.id)
                ? tr('SSH 连接已断开')
                : message(t.ended) || (t.ready ? 'SSH · ' : tr('正在启动终端 · ')) + t.h.name
            }}</span
          >
          <button v-if="t.ended" class="pty-retry" :disabled="busy" @click="open(t.h, false, false, t)">
            <RefreshCw />{{ tr('重新连接') }}
          </button>
          <span v-if="t.ended">{{ tr('重新连接后不会重复执行命令') }}</span>
          <button v-if="queue.length" class="ks-joblink" @click="action('queue')">
            {{ queue[0].host }} · {{ message(queue[0].state) }} {{ queue[0].progress }}%
          </button>
          <button v-if="splitTerm !== t && !twin" @click="closeTabs(t.h)" :disabled="busy">
            <Unplug />{{ tr('断开连接') }}
          </button>
        </div>
      </div>
      <div
        v-if="divided"
        role="separator"
        aria-orientation="vertical"
        :aria-label="tr('调整分栏宽度')"
        :aria-valuenow="ratio"
        :aria-valuemin="32"
        :aria-valuemax="68"
        class="pane-divider"
        tabindex="0"
        @pointerdown="($event.currentTarget as HTMLElement).setPointerCapture($event.pointerId)"
        @pointermove="resizePanels"
        @lostpointercapture="saveLayout"
        @dblclick="setRatio(50)"
        @keydown.left.prevent="setRatio(ratio - 2)"
        @keydown.right.prevent="setRatio(ratio + 2)"
      ></div>
      <div
        v-for="({ view: host, segments, rows, counts, selected, sort, asc }, i) in panels"
        :key="active + '-' + i + '-' + (fileTab?.h === host ? 'main' : 'aux')"
        class="ks-view ks-file-pane"
        :class="{ working: i === side }"
        :data-pane="i"
        :aria-label="dual ? (i === 0 ? tr('左栏') : tr('右栏')) : tr('文件')"
        role="region"
        @pointerdown.capture="choosePane(i)"
        @focusin.capture="choosePane(i)"
        @click.capture="choosePane(i)"
        @contextmenu.capture="choosePane(i)"
      >
        <div class="ks-actions">
          <div class="ks-navtools">
            <button
              class="ico"
              :disabled="!host.past.length"
              :title="tr('后退')"
              :aria-label="tr('后退')"
              @click="history('past')"
            >
              <ChevronLeft />
            </button>
            <button
              class="ico"
              :disabled="!host.future.length"
              :title="tr('前进')"
              :aria-label="tr('前进')"
              @click="history('future')"
            >
              <ChevronRight />
            </button>
            <button
              class="ico"
              :disabled="!segments.length"
              :aria-label="tr('上一级')"
              :title="tr('上一级')"
              @click="nav('/' + segments.slice(0, -1).join('/'))"
            >
              <ArrowUp />
            </button>
          </div>
          <form
            v-if="editingPath && side === i"
            class="ks-path-input"
            @submit.prevent="submitPath"
            @keydown.esc.stop.prevent="editingPath = false"
          >
            <input
              :aria-label="tr('远程绝对路径')"
              v-model="pathDraft"
              :readonly="busy"
              required
              placeholder="/var/log"
              spellcheck="false"
            />
            <button type="submit" :aria-label="tr('转到')" :title="tr('转到路径  Enter')" :disabled="busy">
              <CornerDownLeft />
            </button>
          </form>
          <nav v-else class="ks-crumbs" :aria-label="tr('当前远程目录')">
            <div class="ks-crumb-trail">
              <div>
                <button :title="tr('根目录')" @click="nav('/')"><HardDrive />{{ host.name }}</button>
                <template v-for="(part, i) of segments" :key="i">
                  <ChevronRight /><button
                    :title="part"
                    @click="nav('/' + segments.slice(0, i + 1).join('/'))"
                  >
                    {{ part }}
                  </button>
                </template>
              </div>
            </div>
            <button
              class="ks-edit-path"
              :title="tr('转到远程路径  Ctrl+L')"
              :aria-label="tr('转到路径')"
              @click="action('path')"
            >
              <Pencil />
            </button>
          </nav>
          <div class="ks-tools">
            <template v-if="dual">
              <button
                class="ico"
                :disabled="busy || !selected.length"
                :aria-label="tr('复制到另一栏')"
                :title="tr('复制到另一栏')"
                @click="action('duplicate')"
              >
                <Files />
              </button>
              <button
                class="ico"
                :disabled="busy || !selected.length"
                :aria-label="tr('移动到另一栏')"
                :title="tr('移动到另一栏')"
                @click="action('move')"
              >
                <FolderInput />
              </button>
              <button
                class="ico"
                :aria-label="tr('同步到另一栏')"
                :title="tr('同步到另一栏')"
                :disabled="busy || !host.path || host.loading"
                @click="other && syncFolder(other, host.path)"
              >
                <ArrowRightLeft />
              </button>
              <button
                class="ico"
                :aria-label="tr('仅保留此栏')"
                :title="tr('仅保留此栏')"
                @click="singlePane"
              >
                <PanelRightClose />
              </button>
            </template>
            <template v-else-if="splitTerm">
              <button
                class="ico"
                :aria-label="tr('同步终端目录')"
                :title="tr('同步终端目录') + (splitTerm.cwd ? ' · ' + splitTerm.cwd : '')"
                :disabled="busy || !!splitTerm.ended"
                @click="syncFolder(host, splitTerm.cwd || '', splitTerm)"
              >
                <FolderSync />
              </button>
              <button
                class="ico"
                :aria-label="fileTab?.follow ? tr('停止跟随') : tr('跟随终端目录')"
                :title="fileTab?.follow ? tr('停止跟随') : tr('跟随终端目录')"
                :aria-pressed="!!fileTab?.follow"
                @click="toggleFollow"
              >
                <component :is="fileTab?.follow ? Unlink : Link2" />
              </button>
              <button
                class="ico"
                :aria-label="tr('复制切换目录命令')"
                :title="tr('复制切换目录命令')"
                @click="copyFolderCommand"
              >
                <Terminal />
              </button>
            </template>
            <template v-else>
              <button
                class="ico"
                :aria-label="tr('双栏文件管理')"
                :title="tr('双栏文件管理')"
                :disabled="busy || !host.path || !!host.error"
                @click="dualPane"
              >
                <Columns2 />
              </button>
              <button
                class="ico"
                :aria-label="tr('终端与文件分屏')"
                :title="tr('终端与文件分屏')"
                :disabled="busy || !!host.error"
                @click="splitPane()"
              >
                <PanelRightOpen />
              </button>
            </template>
            <button
              class="ico"
              :title="tr('搜索当前目录')"
              :aria-label="tr('搜索文件')"
              @click="toggleSearch"
            >
              <Search />
            </button>
            <button class="ico" :title="tr('刷新')" :aria-label="tr('刷新')" @click="action('refresh')">
              <RefreshCw :class="{ spin: host.loading }" />
            </button>
            <DropdownMenuRoot>
              <DropdownMenuTrigger class="ico" :title="tr('更多操作')" :aria-label="tr('更多操作')"
                ><Ellipsis
              /></DropdownMenuTrigger>
              <DropdownMenuPortal
                ><DropdownMenuContent class="ks-pop" align="end" :side-offset="6" :collision-padding="12">
                  <DropdownMenuItem v-for="it in menuItems" :key="it.action" @select="menuAction(it.action)"
                    ><component :is="it.icon" />{{ message(it.label) }}</DropdownMenuItem
                  >
                </DropdownMenuContent></DropdownMenuPortal
              >
            </DropdownMenuRoot>
            <span class="ks-divide"></span>
            <button class="ks-btn" :aria-label="tr('上传')" :title="tr('上传文件')" @click="action('upload')">
              <ArrowUpFromLine /><span>{{ tr('上传') }}</span>
            </button>
            <button
              class="ks-btn"
              :aria-label="tr('下载')"
              :title="tr('下载选中项')"
              :disabled="!selected.length"
              @click="action('download')"
            >
              <ArrowDownToLine /><span>{{ tr('下载') }}</span>
            </button>
            <span class="ks-divide"></span>
            <button
              class="ks-btn"
              v-if="!divided"
              :aria-label="tr('打开终端')"
              :title="tr('打开同一主机的终端')"
              :disabled="busy"
              @click="switchView(host, false)"
            >
              <Terminal /><span>{{ tr('打开终端') }}</span>
            </button>
          </div>
        </div>
        <div v-if="(i === side && searchShown) || !!host.filter" class="ks-filequery">
          <Search /><input
            v-model="host.filter"
            @input="host.selected = []"
            :placeholder="tr('在当前目录中搜索')"
            @keydown.esc="toggleSearch"
          /><button class="ico" :aria-label="tr('关闭搜索')" @click="toggleSearch"><X /></button>
        </div>
        <div class="ks-columnarea">
          <ContextMenuRoot>
            <ContextMenuTrigger as-child>
              <div
                class="ks-list"
                :ref="(el) => mountedList(host, el)"
                @scroll="host.scroll = ($event.target as HTMLElement).scrollTop"
                @contextmenu.capture="context"
                @click.self="host.selected = []"
              >
                <div class="ks-columns ks-grid">
                  <button @click="selectSort('name')">
                    {{ tr('名称') }}<component v-if="sort === 'name'" :is="asc ? ArrowUp : ArrowDown" />
                  </button>
                  <button @click="selectSort('size')">
                    {{ tr('大小') }}<component v-if="sort === 'size'" :is="asc ? ArrowUp : ArrowDown" />
                  </button>
                  <button @click="selectSort('modified')">
                    {{ tr('修改时间')
                    }}<component v-if="sort === 'modified'" :is="asc ? ArrowUp : ArrowDown" /></button
                  ><span>{{ tr('权限') }}</span>
                </div>
                <button
                  class="ks-entry ks-grid"
                  v-for="entry of rows"
                  :key="entry.name"
                  :data-file="entry.name"
                  :title="windowsDesktop ? tr('拖到桌面或资源管理器文件夹空白处下载') : undefined"
                  @pointerdown="startOutbound($event, entry)"
                  @pointermove="moveOutbound"
                  @pointerup="finishOutbound"
                  @pointercancel="stopOutbound"
                  @lostpointercapture="stopOutbound"
                  @dragstart.prevent
                  :aria-pressed="selected.includes(entry.name)"
                  :class="{
                    delivered: host.highlight === entry.name,
                    dropinto: i === side && dropPath === join(host.path, entry.name),
                  }"
                  @click="pick(entry, $event)"
                  @dblclick="openEntry(entry)"
                  @keydown.enter.prevent="openEntry(entry)"
                >
                  <span class="ks-filename"
                    ><component
                      :is="fileIcon(entry)"
                      :class="entry.dir ? 'ks-dir' : 'ks-ext-' + entry.name.split('.').pop()"
                    /><span>{{ entry.name }}</span></span
                  >
                  <span>{{ format(entry.dir ? null : entry.size) }}</span><span>{{ displayTime(entry) }}</span
                  ><span>{{ entry.mode }}</span>
                </button>
                <p v-if="host.error || host.loading" class="ks-empty">
                  {{ message(host.error) || tr('正在读取目录…') }}
                  <button v-if="host.error" class="ks-btn" @click="open(host, true, false, current)">
                    {{ tr('重新连接') }}
                  </button>
                </p>
                <p v-else-if="!rows.length" class="ks-empty">
                  {{ host.filter ? tr('没有匹配的文件') : tr('此文件夹为空，拖入文件或点击上传') }}
                </p>
              </div>
            </ContextMenuTrigger>
            <ContextMenuPortal
              ><ContextMenuContent class="ks-pop" :collision-padding="10">
                <ContextMenuItem v-for="it in menuItems" :key="it.action" @select="menuAction(it.action)"
                  ><component :is="it.icon" />{{ message(it.label) }}</ContextMenuItem
                >
              </ContextMenuContent></ContextMenuPortal
            >
          </ContextMenuRoot>
          <div v-if="dropPath && side === i" class="ks-drop">
            {{ dragCount ? tr('上传 {0} 到', countLabel('项', dragCount)) : tr('上传到') }} {{ host.user }}@{{
              host.name
            }}
            ·
            {{ dropPath }}
          </div>
        </div>
        <div class="ks-status">
          <span class="ks-user"
            ><i v-if="!host.error" class="ks-live"></i>{{ host.error ? tr('文件连接异常') : 'SFTP' }} ·
            {{ host.user }}@{{ host.name }}</span
          >
          <button v-if="queue.length" class="ks-joblink" @click="action('queue')">
            {{ queue[0].host }} · {{ message(queue[0].state) }} {{ queue[0].progress }}%
          </button>
          <div v-if="selected.length" class="m4-selection">
            <span
              >{{ tr('已选 {0} 项', selected.length) }} ·
              {{
                format(
                  rows
                    .filter((e) => selected.includes(e.name) && !e.dir)
                    .reduce((a, b) => a + (b.size || 0), 0),
                )
              }}
              {{ rows.some((e) => selected.includes(e.name) && e.dir) ? tr('（不含目录）') : '' }}</span
            >
            <button :aria-label="tr('复制路径')" :title="tr('复制路径')" @click="action('copy')">
              <Copy /><span>{{ tr('复制路径') }}</span></button
            ><button :aria-label="tr('取消选择')" :title="tr('取消选择')" @click="host.selected = []">
              <X /><span>{{ tr('取消选择') }}</span>
            </button>
          </div>
          <span v-else-if="!queue.length"
            >{{ countLabel('文件夹', counts) }} · {{ countLabel('文件', rows.length - counts) }}</span
          >
          <button v-if="!dual || i === 1" @click="closeTabs(host)" :disabled="busy">
            <Unplug />{{ tr('断开连接') }}
          </button>
        </div>
      </div>
    </main>
    <div v-if="dragging" role="status" class="ks-toast">
      {{ tr('拖到桌面或文件夹下载 {0}，按 Esc 取消', countLabel('项', dragging)) }}
    </div>
    <div v-else-if="toast" class="ks-toast" role="status">{{ message(toast) }}</div>
    <ImportHosts
      v-if="importing"
      :groups="groups"
      :hosts="hosts"
      @close="importing = false"
      @imported="imported"
    />
    <RemoteEditor
      v-if="editor"
      :id="editor.view.id"
      :host="editor.view.name"
      :path="editor.path"
      @close="editor = undefined"
      @refresh="refreshEditorDirectory"
    />
    <DialogRoot :open="!!modal" @update:open="!$event && closeModal()">
      <DialogPortal>
        <DialogOverlay class="ks-overlay" />
        <DialogContent
          class="ks-modal"
          :class="{ 'm4-transfer': flow || modal === 'queue', 'profile-dialog': modal === 'host' }"
          @open-auto-focus="focusForm"
          @interact-outside="($event.target as Element).closest('.ks-titlebar') && $event.preventDefault()"
        >
          <div class="ks-modal-head">
            <DialogTitle>{{
              change
                ? tr(changeLabels[change.kind][0])
                : modal === 'host' && draft.id
                  ? tr('编辑主机')
                  : modal === 'group'
                    ? oldGroup
                      ? tr('重命名分组')
                      : tr('新建分组')
                    : message(titles[modal])
            }}</DialogTitle>
            <DialogClose class="ico" :aria-label="tr('关闭弹窗')"><X /></DialogClose>
          </div>
          <DialogDescription>{{
            change
              ? (change.view.production ? tr('生产主机 · ') : '') +
                change.view.user +
                '@' +
                change.view.name +
                ' · ' +
                change.dir
              : modal === 'login'
                ? endpoint(draft)
                : modal === 'host'
                  ? ''
                  : modal === 'queue'
                    ? tr('本次打开应用以来的上传和下载')
                    : ''
          }}</DialogDescription>
          <button
            v-if="busy && change?.kind === 'duplicate'"
            class="ks-link"
            @click="invoke('cancel', { id: change.view.id }).catch(tell)"
          >
            {{ tr('取消复制') }}
          </button>
          <form @submit.prevent="submit(modal === 'host' && (!draft.id || !!secret))">
            <fieldset :disabled="busy">
              <template v-if="change">
                <ul class="change-targets" v-if="change.items.length">
                  <li v-for="entry in change.items" :key="entry.name">
                    <component :is="entry.dir ? Folder : File" /><bdi>{{ entry.name }}</bdi>
                  </li>
                </ul>
                <template v-if="change.kind === 'duplicate' || change.kind === 'move'">
                  <label class="ks-field"
                    >{{ tr('远程目标文件夹')
                    }}<input v-model="change.destination" required list="remote-folders"
                  /></label>
                  <datalist id="remote-folders">
                    <option
                      v-for="entry in change.view.entries.filter((x) => x.dir)"
                      :key="entry.name"
                      :value="join(change.dir, entry.name)"
                    />
                  </datalist>
                  <label v-if="change.items.length === 1" class="ks-field"
                    >{{ tr('目标名称') }}<input v-model="change.name" required
                  /></label>
                  <p>{{ tr('同名文件不会被覆盖。') }}</p>
                </template>
                <template v-else-if="change.kind === 'chmod'">
                  <Permissions v-model="change.mode" />
                  <p v-if="change.items[0].dir">{{ tr('此操作仅影响所选文件夹本身。') }}</p>
                </template>
                <p v-else-if="change.kind === 'remove'" class="delete-warning">
                  {{ tr('删除后无法恢复。只能删除文件和空文件夹。') }}
                </p>
                <label v-else class="ks-field"
                  >{{ change.kind === 'create' ? tr('文件名') : tr('新名称')
                  }}<input
                    v-model="change.name"
                    required
                    @focus="($event.target as HTMLInputElement).select()"
                /></label>
              </template>
              <HostForm
                v-else-if="modal === 'host'"
                v-model="draft"
                v-model:secret="secret"
                v-model:remember="remember"
                :vault="vault"
                :groups="groups"
              />
              <template v-else-if="modal === 'login'">
                <div v-if="!pin && !problem" class="ks-empty">{{ tr('正在连接…') }}</div>
                <template v-if="pin">
                  <div v-if="draft.auth === 'agent'" class="key-line">
                    <KeyRound />{{ draft.agentLabel || 'SSH Agent' }}
                  </div>
                  <template v-else>
                    <div class="key-line" v-if="draft.auth === 'key' && draft.keyPath">
                      <KeyRound />{{ draft.keyPath.split(/[\\/]/).at(-1) }}
                    </div>
                    <SecretField
                      v-if="!saved"
                      ref="secretField"
                      :private-key="draft.auth === 'key'"
                      v-model="secret"
                    />
                    <template v-if="vault">
                      <label v-if="canUseSaved" class="check"
                        ><input type="checkbox" v-model="saved" @change="resetSecret" />{{
                          tr('使用已保存的登录信息')
                        }}</label
                      >
                      <label v-if="!saved" class="check" :title="tr('保存到系统凭据管理器')"
                        ><input type="checkbox" v-model="remember" />{{
                          draft.auth === 'key' ? tr('记住口令') : tr('记住密码')
                        }}</label
                      >
                    </template>
                  </template>
                </template>
              </template>
              <label v-else-if="modal === 'group' || modal === 'mkdir'" class="ks-field"
                >{{ modal === 'group' ? tr('分组名称') : tr('文件夹名称')
                }}<input v-model.trim="newName" maxlength="120" required
              /></label>
              <p v-else-if="modal === 'deleteGroup'">
                {{ tr('删除「{0}」？组内主机将移至未分组。', oldGroup) }}
              </p>
              <p v-else-if="modal === 'delete'">
                {{ tr('删除主机「{0}」及其保存的登录信息？', draft.name) }}
              </p>
              <p v-else-if="modal === 'reset'">
                {{
                  tr(
                    '请先联系管理员确认主机身份变化。重置后将删除 {0} 的信任记录和已保存的登录信息。',
                    draft.address + ':' + draft.port,
                  )
                }}
              </p>
              <p v-else-if="modal === 'forget'">{{ tr('删除「{0}」保存的密码或私钥口令？', draft.name) }}</p>

              <template v-else-if="modal === 'details'"
                ><div class="ks-destination">{{ join(host.path, selected[0] || '') }}</div>
                <p v-for="e in rows.filter((e) => selected.includes(e.name))" :key="e.name">
                  {{ e.mode }} · {{ format(e.dir ? null : e.size) }} · {{ displayTime(e) }}
                </p></template
              >
              <template v-if="flow">
                <div class="ks-destination">
                  <b
                    >{{ flow.h.production ? tr('生产主机 · ') : ''
                    }}{{ flow.up ? tr('上传到') : tr('下载自') }}</b
                  >
                  {{ flow.h.user }}@{{ flow.h.name }} · {{ flow.p }}
                </div>
                <p v-if="flow.destination">{{ tr('本机 ·') }} {{ flow.destination }}</p>
                <div class="m4-summary">
                  <b
                    >{{ countLabel('项', planned.length) }} ·
                    {{ format(planned.reduce((a, x) => a + (x.dir ? 0 : x.size || 0), 0)) }}
                    {{ planned.some((x) => x.dir) ? tr('（不含目录）') : '' }}</b
                  >
                  <label
                    >{{ tr('同名文件') }}
                    <select v-model="skipExisting">
                      <option :value="false">{{ tr('保留两份') }}</option>
                      <option :value="true">{{ tr('跳过') }}</option>
                    </select></label
                  >
                </div>
                <div class="m4-items">
                  <div v-for="item in planned" :key="item.token" class="m4-item">
                    <component :is="item.dir ? Folder : FileText" />
                    <div>
                      <b>{{ item.name }}</b>
                      <small
                        >{{ tr('来源 ·') }} {{ item.dir ? tr('文件夹') : format(item.size) }} ·
                        {{ displayTime(item) }}</small
                      >
                      <small v-if="item.previous"
                        >{{ tr('目标 ·') }}
                        {{ item.previous.dir ? tr('文件夹') : format(item.previous.size) }} ·
                        {{ displayTime(item.previous) }}</small
                      >
                    </div>
                    <strong v-if="item.collision">{{ item.skipped ? tr('跳过') : tr('另存为') }}</strong>
                  </div>
                </div>
                <small>{{ tr('同名文件不会被覆盖。传输中断时，已传输的文件会保留。') }}</small>
              </template>
              <div v-if="modal === 'queue'" class="ks-jobs">
                <label class="parallel"
                  >{{ tr('并行主机数')
                  }}<select v-model.number="parallel">
                    <option v-for="n in 3" :key="n" :value="n">{{ n }}</option>
                  </select></label
                >
                <div v-if="!jobs.length" class="ks-empty"><Inbox />{{ tr('暂无传输任务') }}</div>
                <div class="m4-summary" v-if="jobs.length">
                  <b>{{ countLabel('项', jobs.length) }}　{{ summary }}</b>
                  <button type="button" class="ks-link" v-if="failed.length" @click="retry(failed)">
                    {{ tr('重试失败项') }}
                  </button>
                  <button type="button" class="ks-link" @click="clearDone">{{ tr('清除已结束任务') }}</button>
                </div>
                <div class="ks-job" v-for="job in [...jobs].reverse()" :key="job.id">
                  <b
                    ><component :is="job.upload ? ArrowUpFromLine : ArrowDownToLine" />{{
                      job.entries.map((x) => x.name).join(language === 'en' ? ', ' : '、')
                    }}</b
                  >
                  <small>{{ job.upload ? tr('上传至') : tr('下载自') }} {{ job.host }} · {{ job.path }}</small
                  ><small v-if="job.destination">{{ tr('保存到') }} {{ job.destination }}</small
                  ><small v-if="pending(job) && job.bytes"
                    >{{ format(job.bytes) }} / {{ format(job.total) }} · {{ format(job.speed) }}/s
                    {{ job.entries[0].dir ? tr('（当前文件）') : '' }}</small
                  ><small v-if="job.actual">{{ job.actual }} · {{ countLabel('文件', job.count ?? 0) }}</small
                  ><small v-else-if="job.message">{{ message(job.message) }}</small>
                  <progress
                    v-if="pending(job)"
                    max="100"
                    :value="job.entries[0].dir ? undefined : job.progress"
                  ></progress>
                  <div>
                    <span
                      ><CircleCheck v-if="job.state === '已完成'" />{{ message(job.state) }}
                      {{ pending(job) && !job.entries[0].dir ? job.progress + '%' : '' }}</span
                    >
                    <button type="button" class="ks-link" v-if="job.state === '失败'" @click="retry([job])">
                      {{ tr('从头重试') }}
                    </button>
                    <button
                      v-if="windowsDesktop && job.state === '已完成' && !job.upload"
                      type="button"
                      class="ks-link"
                      @click="copyLocal(job)"
                    >
                      {{ tr('复制到剪贴板') }}
                    </button>
                    <button
                      type="button"
                      class="ks-link"
                      v-if="job.state === '已完成' && !job.upload"
                      @click="reveal(job)"
                    >
                      {{ tr('打开所在文件夹') }}
                    </button>
                    <button
                      type="button"
                      class="ks-link"
                      v-if="job.state === '已完成'"
                      @click="copyPath(join(job.path, job.upload ? job.actual! : job.entries[0].name))"
                    >
                      {{ tr('复制远程路径') }}
                    </button>
                    <button
                      type="button"
                      class="ks-link"
                      v-if="job.state === '传输中' || job.state === '排队中'"
                      @click="controlJob(job, 'pause')"
                    >
                      {{ tr('暂停') }}
                    </button>
                    <button
                      type="button"
                      class="ks-link"
                      v-if="job.state === '已暂停' || job.state === '已挂起'"
                      @click="controlJob(job, 'resume')"
                    >
                      {{ tr('继续') }}
                    </button>
                    <button
                      type="button"
                      class="ks-link"
                      v-if="pending(job)"
                      :disabled="job.state === '正在取消'"
                      @click="controlJob(job, 'cancel')"
                    >
                      {{ tr('取消传输') }}
                    </button>
                    <button
                      type="button"
                      class="ks-link"
                      v-else-if="job.state === '已完成'"
                      @click="locate(job)"
                    >
                      {{ tr('定位远程文件') }}
                    </button>
                  </div>
                </div>
              </div>
              <p v-if="problem" role="alert">{{ message(problem) }}</p>
              <footer v-if="!['queue', 'details'].includes(modal) && (modal !== 'login' || pin)">
                <DialogClose type="button" class="ks-btn">{{ tr('取消') }}</DialogClose>
                <button
                  v-if="modal !== 'host' || !secret"
                  :type="modal === 'host' ? 'button' : 'submit'"
                  @click="modal === 'host' && submit(false)"
                  :disabled="modal === 'login' && !pin"
                  class="ks-btn"
                  :class="{ main: modal !== 'host' || draft.id, destructive: change?.kind === 'remove' }"
                >
                  {{ submitLabel }}
                </button>
                <button
                  v-if="modal === 'host'"
                  type="submit"
                  class="ks-btn"
                  :class="{ main: !draft.id || !!secret }"
                  @click.prevent="submit(true)"
                >
                  {{ tr('保存并连接') }}
                </button>
              </footer>
            </fieldset>
          </form></DialogContent
        ></DialogPortal
      ></DialogRoot
    >
    <CommandPalette v-model:open="palette" :commands="palette ? commands : []" />
  </TabsRoot>
</template>
