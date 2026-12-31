<script setup lang="ts">
import FileMenu from './FileMenu.vue'
import FileWindow from './FileWindow.vue'
import { browseDirectory, cancelBrowse } from './browse'
import { fileStats, nextFileIndex, sortEntries, type RowWindow } from './fileRows'
import type { PhonePage, PhoneTarget, PhoneSession } from './phone'
import { inputHeight } from './phone'
import UploadDock from './UploadDock.vue'
import {
  none,
  type Capabilities,
  type Formats,
  type Dock,
  type SavedItem,
  type ClipboardObjects,
  type SavedTab,
  type SavedHost,
  profile,
  quotePath,
  snippetNames,
  snippetPreview,
  safeError,
  compareLists,
  canExport,
  simpleUpload,
  pathText,
  fileText,
  temporary,
  sameProfile,
  fromBatch,
  localCopies,
} from './exchange'
import type { TermAPI, TermAction, Integration } from './terminalTools'
import CommandPalette, { type WorkspaceCommand } from './CommandPalette.vue'
import type { SyncStart } from './sync/review'
import HostForm from './HostForm.vue'
import { desktopGuard } from './desktopGuard'
import HostStatus from './HostStatus.vue'
import { recordUnfinished, removeTransferRecord, unfinishedTransfers } from './transferHistory'
import { cache as monitorCache, memory as monitorMemory } from './monitor'
import { CopyPlus, Activity, RotateCcw } from '@lucide/vue'
import SecretField from './SecretField.vue'
import { computed, markRaw, nextTick, onMounted, onBeforeUnmount, reactive, ref, watch } from 'vue'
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
  DialogTrigger,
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
  Star,
  ClipboardPaste,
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
import {
  behavior,
  defaults,
  mode,
  dark,
  compact,
  terminalTheme,
  parallel,
  displaySize,
  displayTime,
  preferenceWriter,
} from './settings'
const Preferences = defineAsyncComponent(() => import('./Preferences.vue'))
const ImportHosts = defineAsyncComponent(() => import('./ImportHosts.vue'))
const RemotePicker = defineAsyncComponent(() => import('./RemotePicker.vue'))
const RemoteEditor = defineAsyncComponent(() => import('./RemoteEditor.vue'))
const SyncDialog = defineAsyncComponent(() => import('./sync/FolderSync.vue'))
import { tr, message, countLabel, language, uiSize, terminalSize } from './i18n'
import { available as nextRelease } from './updates'
import WindowControls from './WindowControls.vue'
import ThemePicker from './ThemePicker.vue'
import { themeId } from './terminalThemes'
import logo from '../src-tauri/logo.svg?url'
import { invoke, Channel, isTauri } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { defineAsyncComponent } from 'vue'
const TerminalPane = defineAsyncComponent(() => import('./TerminalPane.vue'))
const PhoneFrame = defineAsyncComponent(() => import('./PhoneFrame.vue'))
const PhoneFiles = defineAsyncComponent(() => import('./PhoneFiles.vue'))
const PhoneTransfers = defineAsyncComponent(() => import('./PhoneTransfers.vue'))
import {
  type Snapshot,
  type Host,
  type Job,
  type Entry,
  type Item,
  type Flow,
  type Choice,
  connectionInput,
  quickTarget,
  matchingHosts,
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
  pending?: { group: string; index: number; row: SavedTab }
  title?: string
  pinned?: boolean
  running?: boolean
  alert?: boolean
  integrated?: boolean
  attention?: boolean
  ordinal: number
  twin?: string
  rightTerm?: boolean
  pair?: string
  cwd?: string
  transferDir?: string
  directoryRevision?: number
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
const settingsPage = ref<{ back: () => boolean }>()
const importing = ref(false)
const viaHosts = reactive(new Map<string, string>())
function connectVia(h: Host, via?: string) {
  if (via) viaHosts.set(h.id, via)
  else viaHosts.delete(h.id)
  void open(h)
}
const tunnelPort = ref<number | null>(null)
const forward = reactive({ host: '127.0.0.1', port: 8080, local: 0 })
async function tunnel(h: Host, change = false) {
  const port = await invoke<number | null>('local_forward', {
    id: h.id,
    destination: change && !tunnelPort.value ? [forward.host, forward.port, forward.local] : null,
    stop: change && !!tunnelPort.value,
  })
  tunnelPort.value = port
}
async function manageTunnel(h: Host) {
  draft.value = { ...h }
  busy.value = true
  try {
    await tunnel(h)
    show('tunnel')
  } catch (e) {
    tell(e)
  } finally {
    busy.value = false
  }
}
const profileText = ref('')
const profilesCopied = ref(false)
function openProfileTransfer() {
  profileText.value = ''
  profilesCopied.value = false
  show('profileTransfer')
}
async function copyProfiles() {
  try {
    const profiles = hosts.value
      .filter((h) => !temporary(h))
      .map(({ name, address, user, port, auth, production }) => ({
        name,
        address,
        user,
        port,
        key: auth === 'key',
        production: !!production,
      }))
    await navigator.clipboard.writeText(
      JSON.stringify({ format: 'EaseShell profiles', version: 1, profiles }, null, 2),
    )
    profilesCopied.value = true
  } catch (e) {
    problem.value = String(e)
  }
}
const profilePreview = computed(() => {
  if (!profileText.value || profileText.value.length > 250_000) return
  try {
    const data = JSON.parse(profileText.value)
    if (
      data?.format !== 'EaseShell profiles' ||
      data.version !== 1 ||
      !Array.isArray(data.profiles) ||
      !data.profiles.length ||
      data.profiles.length > 500
    )
      return
    const seen = new Set(hosts.value.map((h) => h.name.toLowerCase()))
    const candidates = []
    for (const row of data.profiles) {
      if (
        !row ||
        typeof row.name !== 'string' ||
        typeof row.address !== 'string' ||
        typeof row.user !== 'string' ||
        typeof row.key !== 'boolean' ||
        !Number.isInteger(row.port) ||
        row.port < 1 ||
        row.port > 65535 ||
        [row.name, row.address, row.user].some(
          (x) => !x.trim() || x.length > 255 || /[\x00-\x1f\x7f]/.test(x),
        )
      )
        return
      const label = row.name.toLowerCase()
      if (seen.has(label)) continue
      seen.add(label)
      candidates.push({
        name: row.name,
        address: row.address,
        user: row.user,
        port: row.port,
        key: row.key,
        production: row.production === true,
      })
    }
    return { candidates, skipped: data.profiles.length - candidates.length }
  } catch {
    return undefined
  }
})
const importGroup = ref(''),
  menuGroup = ref('')
watch(importing, (v) => {
  if (!v) importGroup.value = ''
})
function groupTarget(e: MouseEvent) {
  menuGroup.value =
    (e.target as HTMLElement).closest<HTMLElement>('[data-host-group]')?.dataset.hostGroup || ''
}
function addToGroup() {
  if (busy.value) return
  edit()
  draft.value.group = menuGroup.value
}
function importToGroup() {
  importGroup.value = menuGroup.value
  importing.value = true
}
function refreshHosts() {
  void reload().catch(tell)
}
function newWindow(h?: Host) {
  void invoke('new_workspace', { id: h?.id ?? null }).catch(tell)
}
const statusRef = ref<InstanceType<typeof HostStatus>>()
const generations = reactive(new Map<string, string>())
const draftIdentities = reactive(new Map<string, string>())
watch(
  () => [...generations.values()],
  (ids) => {
    for (const key of monitorCache.keys()) if (!ids.includes(key)) monitorCache.delete(key)
  },
)
type Live = [Host, string, boolean, boolean]
async function readLive() {
  const live = await invoke<Live[]>('live_sessions')
  if (!Array.isArray(live)) return []
  for (const [h, g, alive] of live) {
    if (alive) generations.set(h.id, g)
    else generations.delete(h.id)
  }
  return live
}
async function viewStatus(h: Host) {
  const tab = tabs.value.find((t) => !t.pending && t.h.id === h.id && !t.ended)
  if (!tab) return
  if (current.value?.h.id !== h.id || current.value?.ended) active.value = tab.id
  await nextTick()
  await nextTick()
  statusRef.value?.show()
}
function cpuAlert(h: Host) {
  const text = language.value === 'en' ? 'CPU above 90% for one minute' : 'CPU 已连续 1 分钟高于 90%'
  tell(h.name + ' · ' + text)
  showNotification(text, () => void viewStatus(h))
}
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
const previewTheme = ref<string | null>(null),
  folded = ref(false),
  mobileNav = ref(false),
  vault = ref(false)
const active = ref(''),
  focusedHost = ref(''),
  current = computed(() => tabs.value.find((t) => t.id === active.value))
function newFolder() {
  return {
    ...folderState(),
    hidden: behavior.showHidden,
    sort: behavior.sortBy,
    asc: behavior.sortBy === 'name',
  }
}
const blank = { ...fresh(), ...newFolder() }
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
  if (android.value) return phonePage.value === 'work' && active.value === t.id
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
  if (f.right) cancelBrowse(f.right)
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
    f.right = reactive({ ...f.h, ...newFolder() })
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
  // Hostless OSC 7 can help with browsing, but must never prefill a transfer.
  const transferDir = /^file:\/\/[^/]+\//i.test(uri) ? path : ''
  if ((tab.cwd === path && tab.transferDir === transferDir) || tab.ended) return
  tab.directoryRevision = (tab.directoryRevision ?? 0) + 1
  tab.cwd = path
  tab.transferDir = transferDir
  if (tab === splitTerm.value) syncEpoch++
}
async function syncFolder(view: View, path: string, term?: Tab, sourcePath = path) {
  if (busy.value || modal.value || offline.has(view.id)) return
  if (!path) {
    action('path')
    return tell(tr('未收到匹配的终端目录，可按 {0} 输入路径', mac ? '⌘L' : 'Ctrl+L'))
  }
  const epoch = ++syncEpoch,
    tab = fileTab.value,
    source = host.value,
    sourceRequest = source.request,
    request = view.request
  const stale = () =>
    epoch !== syncEpoch ||
    fileTab.value !== tab ||
    (!term &&
      (source !== host.value ||
        source.request !== sourceRequest ||
        source.path !== sourcePath ||
        other.value !== view)) ||
    request !== view.request ||
    modal.value ||
    busy.value ||
    editingPath.value ||
    !!incoming ||
    !!outgoing ||
    offline.has(view.id) ||
    (term && (term !== splitTerm.value || term.ended || term.cwd !== path))
  try {
    const listing = await browseDirectory(view, view.id, path)
    if (!listing || stale()) return
    setDirectory(view, ...listing)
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

const connected = (h: Host) => tabs.value.some((t) => !t.pending && t.h.id === h.id)
const offline = reactive(new Set<string>())
async function checkConnection(h: Host) {
  const alive = await invoke<boolean>('session_alive', { id: h.id })
  if (!alive && connected(h)) {
    generations.delete(h.id)
    offline.add(h.id)
    for (const t of tabs.value) {
      if (t.h.id === h.id && t.id.startsWith('f')) {
        t.follow = false
        for (const view of views(t)) {
          cancelBrowse(view)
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
  t.cwd = t.transferDir = undefined
  t.running = t.alert = t.integrated = false
  if (dock.value?.tab === t.id) cancelDock()
  t.ended = message
  void checkConnection(t.h)
    .then((alive) => {
      if (!alive && current.value === t && !temporary(t.h)) scheduleReconnect(t)
    })
    .catch(tell)
}
let reconnectTimer = 0
const reconnecting = ref<string>()
function cancelReconnect() {
  clearTimeout(reconnectTimer)
  reconnecting.value = undefined
}
function scheduleReconnect(tab: Tab) {
  cancelReconnect()
  reconnecting.value = tab.id
  reconnectTimer = window.setTimeout(() => {
    cancelReconnect()
    const profile = hosts.value.find((h) => h.id === tab.h.id && h.revision === tab.h.revision)
    if (
      profile &&
      current.value === tab &&
      offline.has(profile.id) &&
      !hasJob(profile) &&
      !document.hidden &&
      navigator.onLine &&
      !busy.value &&
      !modal.value &&
      !editor.value
    )
      void open(profile, false, true)
  }, 2000)
}
const isFiles = computed(() => active.value.startsWith('f'))
const transferRecords = ref<ReturnType<typeof unfinishedTransfers>>([])
let transferTimer = 0
function flushTransfers() {
  clearTimeout(transferTimer)
  transferTimer = 0
  recordUnfinished(jobs.value.filter((job) => !job.owner.startsWith('temp:')))
}
watch(
  jobs,
  () => {
    if (!transferTimer) transferTimer = window.setTimeout(flushTransfers, 750)
  },
  { deep: true },
)
function forgetTransferRecord(key: string) {
  try {
    removeTransferRecord(key)
    transferRecords.value = unfinishedTransfers()
  } catch (e) {
    tell(e)
  }
}
const queue = computed(() => jobs.value.filter(pending))
const selected = computed(() => host.value.selected)

const sidebarQuery = ref(''),
  sidebarSearch = ref<HTMLInputElement>(),
  groupOpen = reactive<Record<string, boolean>>(Object.create(null))
const draft = ref(fresh()),
  oldGroup = ref(''),
  newName = ref(''),
  modal = ref(''),
  autoLogin = ref(false),
  showProgress = ref(false),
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
const dropPane = ref<number>()
let loaded = false,
  toastTimer = 0
function tell(s: unknown) {
  doneJob.value = undefined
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

function newHost(): Host {
  const auth = behavior.defaultAuth
  return { ...fresh(), auth: android.value && auth === 'agent' ? 'password' : auth }
}
const quickHost = computed(() => {
  const parsed = quickTarget(sidebarQuery.value)
  if (parsed)
    return { ...newHost(), address: parsed.address, port: parsed.port || 22, user: parsed.user || '' }
})
function quickConnect() {
  if (!quickHost.value || busy.value) return
  resetSecret()
  draft.value = { ...quickHost.value }
  show('temporary')
}
function saveTemporary(h: Host) {
  edit({
    ...fresh(),
    name: h.name,
    address: h.address,
    user: h.user,
    port: h.port,
    auth: h.auth,
    agentId: h.agentId,
    agentLabel: h.agentLabel,
    production: h.production,
  })
}
const groupedHosts = computed(() => {
  const map = new Map<string, Host[]>()
  for (const h of matchingHosts(hosts.value, sidebarQuery.value)) {
    if (!map.has(h.group)) map.set(h.group, [])
    map.get(h.group)!.push(h)
  }
  return map
})
const matches = (g: string) => groupedHosts.value.get(g) || []
async function reload() {
  const data = await invoke<Snapshot>('workspace')
  hosts.value = data.hosts
  groups.value = [...data.groups, '']
  for (const g of groups.value) groupOpen[g] ??= true
  if (!loaded) {
    mode.value = ['light', 'system'].includes(data.theme) ? data.theme : 'dark'
    Object.assign(behavior, defaults, data.behavior)
    if (typeof Notification === 'undefined' || Notification.permission !== 'granted')
      behavior.notifications = false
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
function preferenceError() {
  tell('设置未保存，请重试')
}
const writePreferences = preferenceWriter('preference', preferenceError)
const writeLayout = preferenceWriter('save_layout', preferenceError)
function savePreferences() {
  if (loaded)
    void writePreferences({
      theme: mode.value,
      compact: compact.value,
      terminalTheme: terminalTheme.value,
      reading: { language: language.value, uiSize: uiSize.value, terminalSize: terminalSize.value },
      behavior: { ...behavior },
    })
}
function retrySettings() {
  savePreferences()
  saveLayout()
}
watch(
  [dark, language, uiSize],
  () => {
    document.documentElement.dataset.ease = dark.value ? 'dark' : 'light'
    document.documentElement.lang = language.value
    document.documentElement.style.setProperty('--ui-size', uiSize.value + 'px')
  },
  { flush: 'sync', immediate: true },
)
watch([mode, compact, terminalTheme, language, uiSize, terminalSize, behavior], savePreferences, {
  flush: 'sync',
  deep: true,
})
const sort = computed(() => host.value.sort),
  asc = computed(() => host.value.asc)
function selectSort(field: typeof sort.value) {
  const h = host.value
  h.asc = h.sort === field ? !h.asc : field === 'name'
  h.sort = field
}
const collator = computed(() => new Intl.Collator(language.value, { numeric: true }))

const record = ref<SavedItem>()
const libraryType = ref<'workspace' | 'all'>('all')
const recordBody = ref('')
const useShell = ref<'copy' | 'posix'>('copy')
const params = ref<Record<string, string>>({})
const insertPath = ref('')
let insertTo: Tab | undefined
let insertEpoch = 0
let followPlace: SavedItem | undefined
const workspaces = computed(() => savedItems.value.filter((r) => r.data.kind === 'workspace'))
const places = computed(() =>
  savedItems.value.filter((r) => r.data.kind === 'place' && sameProfile(r.data.host, host.value)),
)
const libraryList = computed(() => (libraryType.value === 'all' ? savedItems.value : workspaces.value))
const commandPreview = computed(() =>
  insertPath.value
    ? useShell.value === 'posix'
      ? quotePath(insertPath.value)
      : insertPath.value
    : snippetPreview(recordBody.value, params.value),
)
const canStore = computed(() => tabs.value.some((t) => !t.pending && !temporary(t.h)))
const recordTitles = { place: '收藏当前目录', workspace: '保存工作区', snippet: '命令片段' } as const
function showLibrary(type: 'workspace' | 'all' = 'all') {
  libraryType.value = type
  show('library')
}
function editRecord(item: SavedItem) {
  record.value = item
  recordBody.value = item.data.kind === 'snippet' ? item.data.body : ''
  show('record')
  newName.value = item.name
}
function savePlace(path: string, both = false) {
  const h = host.value,
    f = fileTab.value
  if (!path || !f || temporary(h) || h.loading || h.error) return
  editRecord({
    id: '',
    name: path.split('/').at(-1) || '/',
    data: {
      kind: 'place',
      host: profile(h),
      path: both ? f.h.path : path,
      right: both ? f.right?.path : undefined,
    },
  })
}
function newSnippet() {
  editRecord({ id: '', name: '', data: { kind: 'snippet', body: '' } })
}
function workspaceSnapshot(): SavedItem['data'] | undefined {
  const source = tabs.value.filter((t) => !t.pending && !temporary(t.h))
  if (!source.length) return
  const index = (id?: string) => {
    const n = source.findIndex((t) => t.id === id)
    return n < 0 ? undefined : n
  }
  const saved = source.map((t): SavedTab => ({
    host: profile(t.h),
    files: t.id.startsWith('f'),
    title: t.title,
    pinned: !!t.pinned,
    path: t.h.path || undefined,
    right: t.dual ? t.right?.path : undefined,
    side: t.side,
    pair: index(t.pair),
    twin: index(t.twin),
    rightTerm: t.rightTerm,
  }))
  return { kind: 'workspace', tabs: saved, active: index(active.value) ?? 0, ratio: ratio.value }
}
const lastWorkspaceKey = 'ease:last-workspace:v1'
const lastWorkspace = ref<SavedItem['data']>()
try {
  const data = JSON.parse(localStorage.getItem(lastWorkspaceKey) ?? 'null')
  if (data?.kind === 'workspace' && Array.isArray(data.tabs) && data.tabs[data.active]?.host)
    lastWorkspace.value = data
} catch {
  // The named workspaces remain available if browser storage is unavailable.
}
watch(workspaceSnapshot, (data) => {
  if (!data || current.value?.pending) return
  lastWorkspace.value = data
  try {
    localStorage.setItem(lastWorkspaceKey, JSON.stringify(data))
  } catch {
    // A snapshot can still be restored in this window.
  }
})
function continueWorkspace() {
  if (!lastWorkspace.value || tabs.value.length) return
  restoreGroup({ id: '', name: tr('继续上次工作'), data: lastWorkspace.value })
  if (current.value?.pending) connectSaved(current.value)
}
function saveWorkspace() {
  const data = workspaceSnapshot()
  if (!data) return
  editRecord({
    id: '',
    name: '',
    data,
  })
}
async function saveRecord() {
  const item = record.value!
  if (!newName.value.trim()) throw new Error('请检查名称、主机和保存内容')
  const data = item.data.kind === 'snippet' ? { kind: 'snippet', body: recordBody.value } : item.data
  await invoke('save_item', { item: { id: item.id, name: newName.value.trim(), data } })
  await readLibrary()
  record.value = undefined
  tell('已保存')
}
async function readLibrary() {
  savedItems.value = (await invoke<SavedItem[]>('saved_items')) || []
}
function removeRecord(item: SavedItem) {
  record.value = item
  show('removeRecord')
}
function findSaved(h: SavedHost) {
  return hosts.value.find((v) => sameProfile(v, h))
}
function restoreGroup(item: SavedItem) {
  const data = item.data
  if (data.kind !== 'workspace') return
  const group = crypto.randomUUID()
  const additions = data.tabs.map((row, index): Tab => {
    const h = findSaved(row.host)
    const profile = h ?? { ...fresh(), ...row.host, name: endpoint(row.host) }
    return {
      id: 'w' + crypto.randomUUID(),
      h: { ...profile, ...newFolder() },
      ended: '',
      ready: false,
      title: row.title || undefined,
      pinned: row.pinned,
      ordinal: ++nextOrdinal,
      pending: { group, index, row },
    }
  })
  tabs.value.push(...additions)
  active.value = additions[data.active].id
  setRatio(data.ratio)
}
function realize(tab: Tab, h: Host) {
  const group = tab.pending?.group
  if (!group) return
  const list = tabs.value.filter((t) => t.pending?.group === group && sameProfile(t.pending.row.host, h))
  const byIndex = new Map(list.map((t) => [t.pending!.index, t]))
  const configs = list.map((t) => t.pending!.row)
  for (const t of list) {
    const row = t.pending!.row
    t.h = { ...h, ...newFolder() }
    t.ended = ''
    t.pending = undefined
    t.id = (row.files ? 'f' : 't') + crypto.randomUUID()
    if (row.files) {
      void load(t.h, row.path || '.')
      if (row.right) {
        t.dual = true
        t.side = row.side === 1 ? 1 : 0
        t.right = { ...h, ...newFolder() }
        void load(t.right, row.right)
      }
    }
  }
  list.forEach((t, i) => {
    const row = configs[i]
    if (row.pair != null) t.pair = byIndex.get(row.pair)?.id
    if (row.twin != null) t.twin = byIndex.get(row.twin)?.id
    t.rightTerm = !!row.rightTerm
  })
  active.value = tab.id
}
function connectSaved(tab: Tab) {
  const h = tab.pending && findSaved(tab.pending.row.host)
  if (!h) return tell('主机已更改或删除')
  void open(h, !!tab.pending?.row.files, false, tab)
}
async function goPlace(item: SavedItem) {
  if (item.data.kind !== 'place') return
  const { host: ref, path, right } = item.data
  const h = findSaved(ref)
  if (!h) return tell('主机已更改或删除')
  if (!connected(h) || offline.has(h.id)) {
    followPlace = item
    await open(h, true)
    return
  }
  if (!fileTab.value || host.value.id !== h.id) openTab(h, true, false, true)
  const f = fileTab.value
  if (!f) return
  f.follow = false
  if (!right) {
    await load(host.value, path)
    return
  }
  f.pair = undefined
  f.side = 0
  f.dual = true
  f.right ??= { ...h, ...newFolder() }
  await Promise.all([load(f.h, path), load(f.right, right)])
}
function activateRecord(item: SavedItem) {
  if (item.data.kind === 'place') {
    modal.value = ''
    void goPlace(item)
  } else if (item.data.kind === 'workspace') {
    record.value = item
    show('restore')
  } else {
    const t = splitTerm.value ?? current.value
    prepareInsert(t?.id.startsWith('t') ? t : undefined, item.data.body)
  }
}
function prepareInsert(tab: Tab | undefined, body: string, path = '') {
  insertTo = tab?.ready && !tab.ended ? tab : undefined
  insertEpoch = focusEpoch
  recordBody.value = body
  insertPath.value = path
  useShell.value = 'copy'
  params.value = Object.fromEntries(snippetNames(body).map((name) => [name, '']))
  show('insert')
}
function insertJob(j: Job) {
  const tab =
    tabs.value.find((t) => t.id === j.tab && t.id.startsWith('t')) ??
    tabs.value.find((t) => t.h.id === j.owner && t.id.startsWith('t') && !t.ended)
  if (!tab || offline.has(tab.h.id) || tab.h.revision !== j.revision) return tell('请选择终端')
  if (!visibleTerm(tab)) active.value = tab.id
  prepareInsert(tab, '', join(j.path, j.actual || j.entries[0].name))
}
async function insertCommand() {
  const value = commandPreview.value
  if (!value) return
  if (useShell.value === 'copy') {
    await navigator.clipboard.writeText(value)
    tell('已复制')
    return
  }
  const t = insertTo
  if (!t || !visibleTerm(t) || t.ended || !t.ready || insertEpoch !== focusEpoch || offline.has(t.h.id))
    throw new Error('连接已变化，请重新选择')
  const id = t.id
  modal.value = ''
  await nextTick()
  if (t.id === id && visibleTerm(t) && insertEpoch === focusEpoch) terminals.get(id)?.paste(value)
}
function itemSummary(item: SavedItem) {
  const d = item.data
  if (d.kind === 'place') return endpoint(d.host) + ' · ' + d.path + (d.right ? ' ↔ ' + d.right : '')
  if (d.kind === 'workspace') return tr('工作区') + ' · ' + countLabel('项', d.tabs.length)
  return tr('命令片段')
}

const comparison = ref<{ tab: string; left: number; right: number; diff: Map<string, string> }>()
const diffOnly = ref(false)
const difference = computed(() => {
  const f = fileTab.value,
    c = comparison.value
  if (!f?.dual || !f.right || !c || c.tab !== f.id || f.h.request !== c.left || f.right.request !== c.right)
    return
  return c.diff
})
const syncStart = ref<SyncStart>()
const syncVisible = ref(false)
const syncHosts = computed(() =>
  Array.from(
    new Map(
      tabs.value.filter((t) => !t.pending && !t.ended && !offline.has(t.h.id)).map((t) => [t.h.id, t.h]),
    ).values(),
  ).map((h) => ({
    id: h.id,
    name: h.name,
    address: endpoint(h),
    paths: optionsFor(h),
    generation: generations.get(h.id),
  })),
)
function openSync(path: string) {
  if (!path) return
  const peer = other.value
  syncStart.value = {
    from: { id: host.value.id, path },
    to: peer?.path && peer.path !== path ? { id: peer.id, path: peer.path } : undefined,
  }
}
function syncTasks() {
  closeModal()
  const h = current.value?.h
  syncStart.value =
    h && !offline.has(h.id) && !current.value?.pending && !current.value?.ended
      ? { from: { id: h.id, path: fileTab.value ? host.value.path : current.value?.transferDir || '' } }
      : {}
}
function reloadSync(id: string) {
  if (!id) return
  for (const tab of tabs.value)
    if (tab.id.startsWith('f') && tab.h.id === id)
      for (const v of views(tab)) if (v.path && !v.loading) void load(v, v.path)
}
function compare() {
  const f = fileTab.value
  if (!f?.dual || !f.right || views(f).some((v) => !v.path || v.error || v.loading))
    return tell('请等待目录加载完成')
  diffOnly.value = false
  comparison.value = {
    tab: f.id,
    left: f.h.request,
    right: f.right.request,
    diff: compareLists(f.h.entries, f.right.entries),
  }
}
watch([active, () => fileTab.value?.dual], () => {
  comparison.value = undefined
})
function selectedEntries(view: View) {
  if (!view.selected.length) return []
  const names = new Set(view.selected)
  return view.entries.filter((e) => names.has(e.name))
}
let menuOwner: { view: View; rev: number; selected: string[]; element: HTMLElement | null } | undefined
function menuClose() {
  const snapshot = menuOwner
  menuOwner = undefined
  requestAnimationFrame(() => {
    if (!snapshot || snapshot.view !== host.value || !idleForTransfer() || editingPath.value) return
    const list = lists.get(snapshot.view)
    const target = snapshot.element?.isConnected ? snapshot.element : list
    target?.focus({ preventScroll: true })
  })
}
function menuSelect(kind: string) {
  const before = menuOwner,
    v = host.value
  if (
    !before ||
    v !== before.view ||
    before.rev !== v.request ||
    !v.selected.every((s, i) => s === before.selected[i]) ||
    v.selected.length !== before.selected.length
  )
    return tell('目录已变化，请重新选择')
  menuAction(kind)
}
let exporting = false
async function exportFiles(drag = false) {
  const view = host.value
  if (exporting || view.loading || view.error || !caps.value.pasteRemoteIntoOs || offline.has(view.id)) return
  const items = selectedEntries(view)
  if (!canExport(items)) return tell('请选择普通文件，文件夹请使用下载到…')
  exporting = true
  try {
    await invoke('export_remote', { id: view.id, dir: view.path, items, drag })
    if (!drag) tell('请在资源管理器中粘贴，15 分钟内保持连接')
  } catch (e) {
    if (String(e) !== '已取消') tell(e)
  } finally {
    exporting = false
  }
}
async function remoteCopy() {
  const view = host.value
  if (!view.selected.length || !caps.value.copyRemoteWithinSession || view.error || view.loading) return
  const items = selectedEntries(view)
  if (items.some((e) => !e.regular && !e.dir)) return tell('不支持链接和特殊文件')
  try {
    await invoke('copy_remote', { id: view.id, dir: view.path, items })
    tell(tr('在此连接内已复制 {0} 项', items.length))
  } catch (e) {
    tell(e)
  }
}
function showOther(path: string) {
  if (!dual.value) dualPane()
  const destination = other.value
  if (!destination) return
  void load(destination, path)
}
async function keyboardMenu() {
  const v = host.value
  const list = lists.get(v)
  const rev = v.request
  const names = new Set(v.selected)
  const index = names.size ? rows.value.findIndex((entry) => names.has(entry.name)) : -1
  if (index >= 0) {
    windowsForFiles.get(v)?.reveal(index)
    await nextTick()
  }
  if (host.value !== v || v.request !== rev || !idleForTransfer()) return
  const row = Array.from(list?.querySelectorAll<HTMLElement>('[data-file]') ?? []).find((el) =>
    names.has(el.dataset.file!),
  )
  if (names.size && !row) return
  const el = row ?? list
  if (!el) return
  el.scrollIntoView({ block: 'nearest' })
  const rect = el.getBoundingClientRect()
  el.dispatchEvent(
    new MouseEvent('contextmenu', {
      bubbles: true,
      cancelable: true,
      button: 2,
      clientX: rect.left + 32,
      clientY: rect.top + (row ? rect.height / 2 : 45),
    }),
  )
}

// Selection, scroll and filter changes must not re-sort the entire directory.
const orderedViews = computed(() => {
  const f = fileTab.value
  if (!f) return []
  return (dual.value ? views(f) : [f.h]).map((view) => ({
    view,
    entries: sortEntries(view.entries, view.sort, view.asc, behavior.foldersFirst, collator.value),
  }))
})
const visibleViews = computed(() =>
  orderedViews.value.map(({ view, entries }) => {
    const hidden = view.hidden
    const query = view.filter.toLowerCase()
    const diff = diffOnly.value ? difference.value : undefined
    const rows = entries.filter(
      (e) =>
        (hidden || !e.name.startsWith('.')) &&
        (!query || e.name.toLowerCase().includes(query)) &&
        (!diff || diff.has(e.name)),
    )
    return {
      view,
      rows,
      counts: rows.reduce((n, e) => n + Number(e.dir), 0),
      segments: view.path.split('/').filter(Boolean),
      sort: view.sort,
      asc: view.asc,
    }
  }),
)
const panels = computed(() =>
  visibleViews.value.map((panel) => {
    const selected = panel.view.selected
    const selectedNames = new Set(selected)
    const chosen = selectedNames.size ? panel.view.entries.filter((e) => selectedNames.has(e.name)) : []
    return { ...panel, selected, selectedNames, chosen, selectionLabel: fileSummary(fileStats(chosen), true) }
  }),
)
watch(diffOnly, (only) => {
  if (!only || !difference.value) return
  for (const { view } of visibleViews.value)
    view.selected = view.selected.filter((n) => difference.value?.has(n))
})
const rows = computed(() => visibleViews.value[side.value]?.rows ?? [])
const windowsDesktop = navigator.platform.startsWith('Win')
const customFrame = windowsDesktop && isTauri()
const lists = new WeakMap<View, HTMLElement>()
const windowsForFiles = new WeakMap<View, RowWindow>()
function bindWindow(view: View, api?: RowWindow) {
  if (api) windowsForFiles.set(view, api)
  else windowsForFiles.delete(view)
}

const caps = ref<Capabilities>(none)
const android = computed(
  () => caps.value.platform === 'android' || (!caps.value.platform && /Android/i.test(navigator.userAgent)),
)
const phonePage = ref<PhonePage>('hosts')
const phoneFrame = ref<{ back: () => boolean; focusSearch: () => void }>()
const phoneFiles = ref<{ back: () => boolean }>()
const frameSheet = ref(false),
  fileSheet = ref(false)
function chooseSession(id: string) {
  const tab = tabById(id)
  if (!tab) return
  active.value = id
  phonePage.value = 'work'
  tab.attention = false
}
async function closeSession(tab: PhoneSession) {
  const previous = phonePage.value
  await closeTabs(tab.h, tab.id)
  if (!tabs.value.length) phonePage.value = 'hosts'
  else if (previous === 'sessions') phonePage.value = 'sessions'
}
function phoneCommand({ cmd, host: h }: PhoneTarget) {
  if (busy.value) return
  switch (cmd) {
    case 'new':
      return edit()
    case 'queue':
      return action('queue')
    case 'quick':
      return quickConnect()
    case 'group':
      return group()
    case 'import':
      importing.value = true
      return
    case 'library':
      return showLibrary()
  }
  if (!h) return
  switch (cmd) {
    case 'connect':
    case 'files':
      if (phonePage.value === 'work' && current.value?.h.id === h.id) return switchView(h, cmd === 'files')
      return open(h, cmd === 'files')
    case 'extra':
      return open(h, false, true)
    case 'reconnect':
      return open(h, isFiles.value, false, current.value)
    case 'rename':
      return renameTab(active.value, h)
    case 'disconnect':
      return closeTabs(h)
    case 'save':
      return saveTemporary(h)
    case 'pin':
      return pinHost(h)
    case 'edit':
      return edit(h)
    case 'clone':
      return cloneProfile(h)
    case 'delete':
    case 'reset':
      return manage(h, cmd)
  }
}
function phoneFileAction(kind: string) {
  if (kind === 'shared') return choose('shared')
  if (kind === 'reconnect') return open(host.value, true, false, current.value)
  return action(kind)
}
function phoneBack(e: Event) {
  if (!android.value) return
  if (document.querySelector('[role="dialog"],[role="menu"]')) {
    e.preventDefault()
    const target = document.activeElement || document.body
    target.dispatchEvent(
      new KeyboardEvent('keydown', { bubbles: true, cancelable: true, key: 'Escape', code: 'Escape' }),
    )
    return
  }
  if (dock.value) {
    e.preventDefault()
    cancelDock()
    return
  }
  if (!idleForTransfer() || busy.value) {
    e.preventDefault()
    return
  }
  if (phonePage.value === 'work' && isFiles.value && phoneFiles.value?.back()) {
    e.preventDefault()
    return
  }
  if (phoneFrame.value?.back()) e.preventDefault()
}
watch(phonePage, () => {
  if (!android.value) return
  ++focusEpoch
  ++intakeKey
  if (phonePage.value !== 'work' && document.activeElement instanceof HTMLElement)
    document.activeElement.blur()
})
const sharePending = ref(false)
let documentCheck = 0
async function documents(dismiss = false) {
  if (!android.value || document.hidden) return
  const key = ++documentCheck
  try {
    const state = await invoke<{ shared: boolean; interrupted: boolean }>('document_status', { dismiss })
    if (state.interrupted) tell('上次传输被中断，请核对目标后重新选择文件')
    if (key === documentCheck) sharePending.value = state.shared
  } catch (e) {
    if (key === documentCheck) tell(e)
  }
}
function foreground() {
  if (!android.value || document.hidden) return
  void documents()
  const live = new Map(tabs.value.filter((t) => !t.pending).map((t) => [t.h.id, t.h]))
  for (const h of live.values()) void checkConnection(h).catch(() => {})
}
const dock = ref<Dock>()
const terminals = new Map<string, TermAPI>()
const dropTerminal = ref('')
const recent = reactive(new Map<string, string[]>())
watch(
  () => behavior.recentDirs,
  (enabled) => {
    if (!enabled) recent.clear()
  },
)
const savedItems = ref<SavedItem[]>([])
const termDownload = ref<{
  tab: Tab
  path: string
  locate: boolean
  deep?: boolean
  view?: View
  valid: () => boolean
}>()
const promptPath = ref('')
const doneJob = ref<Job>()
let focusEpoch = 0
let readingPaste = false
let validPlan: (() => boolean) | undefined
let intakeKey = 0
const mac = navigator.platform.startsWith('Mac')
function searchBelow() {
  const tab = fileTab.value,
    h = host.value
  if (!tab || !h.path || h.error || h.loading || !idleForTransfer()) return
  termDownload.value = { tab, path: '', view: h, locate: false, deep: true, valid: stage(h) }
}
function closePicker() {
  const d = termDownload.value
  termDownload.value = undefined
  if (d) restoreFocus(d.tab.id)
}
async function downloadPick(dir: string, entry: Entry, locate: boolean) {
  const d = termDownload.value
  if (!d || busy.value) return
  if (!d.valid()) {
    closePicker()
    return tell('目标已切换，请重新选择')
  }
  const h = d.view ?? d.tab.h
  if (locate) {
    closePicker()
    if (d.deep) {
      await load(h, dir)
      if (!h.error) await highlight(h, entry.name)
    } else await fromTerminal(h, join(dir, entry.name))
    return
  }
  busy.value = true
  try {
    const choices = await invoke<Choice[]>('choose', { kind: 'download', count: 1 })
    if (!d.valid() || d !== termDownload.value) {
      release(choices)
      closePicker()
      return tell('目标已切换，请重新选择')
    }
    if (!choices.length) return
    termDownload.value = undefined
    await preview(h, dir, 'download', choices, [entry], { tab: d.tab.id }, d.valid)
  } catch (e) {
    tell(e)
  } finally {
    busy.value = false
  }
}
function terminalRef(t: Tab, value: unknown) {
  if (value) terminals.set(t.id, value as TermAPI)
  else terminals.delete(t.id)
}
function hostById(id: string) {
  return hosts.value.find((h) => h.id === id) ?? tabs.value.find((t) => t.h.id === id)?.h
}
function stage(h: View, term?: Tab) {
  const initial = active.value,
    request = h.request,
    path = h.path,
    epoch = focusEpoch,
    revision = term?.directoryRevision
  const id = term?.id
  return () =>
    epoch === focusEpoch &&
    active.value === initial &&
    !offline.has(h.id) &&
    (term
      ? term.id === id &&
        visibleTerm(term) &&
        term.ready &&
        !term.ended &&
        term.directoryRevision === revision &&
        tabs.value.includes(term)
      : host.value === h && h.request === request && h.path === path && !h.loading && !h.error)
}
function optionsFor(h: Host) {
  return Array.from(
    new Set(
      [
        ...tabs.value
          .filter((t) => t.h.id === h.id && t.id.startsWith('f'))
          .flatMap((t) => views(t).map((v) => v.path)),
        ...(recent.get(h.id) ?? []),
        ...savedItems.value.flatMap(({ data }) =>
          data.kind === 'place' && sameProfile(data.host, h) ? [data.path, data.right || ''] : [],
        ),
        '/',
      ].filter(Boolean),
    ),
  )
}
function idleForTransfer() {
  return (
    !syncVisible.value &&
    !palette.value &&
    !importing.value &&
    !editor.value &&
    !settingsOpen.value &&
    !modal.value &&
    !dock.value &&
    !termDownload.value &&
    previewTheme.value === null
  )
}
function restoreFocus(tab?: string) {
  nextTick(() => {
    if (!idleForTransfer()) return
    if (!tab && current.value?.id.startsWith('t')) terminals.get(current.value.id)?.focus()
    else if (tab && terminals.has(tab)) terminals.get(tab)?.focus()
    else if (fileTab.value) lists.get(host.value)?.focus({ preventScroll: true })
  })
}
function cancelDock() {
  const d = dock.value
  if (!d) return
  release(d.choices)
  dock.value = undefined
  validPlan = undefined
  restoreFocus(d.tab)
}
async function pasteInstead() {
  const d = dock.value
  const guard = validPlan
  if (!d?.text || !guard?.()) return cancelDock()
  if (busy.value) return
  busy.value = true
  try {
    await unchanged(d.stamp)
  } catch (e) {
    if (d === dock.value) cancelDock()
    return tell(e)
  } finally {
    busy.value = false
  }
  if (d !== dock.value) return
  cancelDock()
  nextTick(() => {
    if (!guard() || !idleForTransfer()) return
    if (d.terminal) terminals.get(d.tab)?.paste(d.text!)
    else showPastedPath(d.text!)
  })
}
function showPastedPath(text: string) {
  const path = fileText(text)
  if (!path) return tell('请复制文件，或粘贴远程绝对路径')
  promptPath.value = path
  show('toPath')
}
async function unchanged(stamp?: number) {
  if (stamp != null && (await invoke<Formats>('paste_formats')).stamp !== stamp)
    throw new Error('剪贴板内容已变化，请重新粘贴')
}
function rejectedItems(choices: Choice[]) {
  return choices.filter((x) => x.rejected).map((x) => x.name + ' · ' + message(x.rejected))
}
async function receiveObjects(
  h: View,
  path: string,
  kind: string,
  choices: Choice[],
  guard: () => boolean,
  term?: Tab,
  data?: ClipboardObjects,
) {
  if (!guard() || !idleForTransfer()) {
    release(choices)
    return tell('目标已切换，请重新选择')
  }
  const rejected = [...rejectedItems(choices), ...(data?.rejected ?? [])]
  choices = choices.filter((x) => !!x.token && !x.rejected)
  if (!choices.length) {
    if (rejected.length) tell('请先将文件保存到本机，或选择文件上传')
    return
  }
  validPlan = guard
  if (term || data?.image) {
    dock.value = {
      tab: term?.id ?? active.value,
      h,
      choices,
      path,
      options: optionsFor(h),
      image: data?.image,
      text: data?.image ? data.text : undefined,
      stamp: data?.stamp,
      cut: data?.cut,
      rejected,
      terminal: !!term,
      title: kind,
      error: '',
    }
    return
  }
  await preview(h, path, kind, choices, [], { rejected, stamp: data?.stamp, cut: data?.cut }, guard)
}
async function pasteObjects(h: View, term?: Tab, to?: string) {
  if (readingPaste || busy.value || !idleForTransfer() || offline.has(h.id)) return
  if (!caps.value.pasteLocalFiles) return tell('请使用文件选择器上传')
  const context = stage(h, term),
    key = ++intakeKey,
    valid = () => key === intakeKey && context()
  if (!valid()) return
  readingPaste = true
  let hold: Choice[] = []
  try {
    const data = await invoke<ClipboardObjects>('inspect_paste', { id: h.id })
    hold = data.files
    await unchanged(data.stamp)
    if (!valid() || !idleForTransfer() || busy.value) throw new Error('目标已切换，请重新选择')
    if (data.remote) {
      if (term) return tell('请在原连接的文件栏粘贴')
      if (hasJob(h)) return tell('请先完成传输')
      const { dir, items } = data.remote
      const destination = to || h.path
      const name = items.length === 1 && dir === destination ? tr('副本 - {0}', items[0].name) : items[0].name
      change.value = {
        kind: 'duplicate',
        view: h,
        dir,
        items,
        destination,
        name,
        mode: '',
        sourceStamp: data.stamp,
        targetPath: h.path,
      }
      validPlan = valid
      show('change')
    } else if (data.files?.length) {
      hold = []
      await receiveObjects(
        h,
        term ? term.transferDir || '' : to || h.path,
        'paste',
        data.files,
        valid,
        term,
        data,
      )
    } else if (data.text) {
      if (term) terminals.get(term.id)?.paste(data.text)
      else showPastedPath(data.text)
    } else tell('剪贴板没有可粘贴的内容')
  } catch (e) {
    release(hold)
    tell(e)
  } finally {
    readingPaste = false
  }
}
async function confirmDock(path: string, entries: Entry[], skip: boolean) {
  const d = dock.value
  if (!d || busy.value) return
  if (!validPlan?.()) {
    cancelDock()
    return tell('目标已切换，请重新选择')
  }
  busy.value = true
  try {
    const f: Flow = {
      tab: d.tab,
      h: d.h,
      up: true,
      p: path,
      items: d.choices,
      existing: entries,
      stamp: d.stamp,
      image: !!d.image,
    }
    await commitBatch(f, skip, validPlan)
    dock.value = undefined
    validPlan = undefined
    restoreFocus(d.tab)
  } catch (e) {
    if (String(e).includes('已变化') || String(e).includes('切换')) {
      cancelDock()
      tell(e)
    } else d.error = String(e)
  } finally {
    busy.value = false
  }
}
async function termRequest(tab: Tab, type: TermAction, value = '') {
  if (!visibleTerm(tab) || tab.ended || !tab.ready || !idleForTransfer() || busy.value) return
  if (type === 'paste') return pasteObjects(tab.h, tab)
  if (type === 'split') return twin.value ? separate(tab) : splitTerminal(tab)
  if (type === 'alert') {
    tab.alert = !tab.alert
    return
  }
  if (type === 'upload') {
    const valid = stage(tab.h, tab)
    busy.value = true
    try {
      const choices = await invoke<Choice[]>('choose', { kind: 'upload', count: 0 })
      if (choices.length) await receiveObjects(tab.h, tab.transferDir || '', 'upload', choices, valid, tab)
    } catch (e) {
      tell(e)
    } finally {
      busy.value = false
    }
    return
  }
  if (type === 'download' || type === 'locate') {
    if (value && !pathText(value)) return tell('路径无效')
    const reported = fileText(tab.transferDir || '')
    const selected = pathText(value)
    if (type === 'locate' && selected && (fileText(selected) || reported))
      return fromTerminal(tab.h, fileText(selected) || join(reported, selected))
    termDownload.value = { tab, path: value, locate: type === 'locate', valid: stage(tab.h, tab) }
    return
  }
  await nextTick()
  terminals.get(tab.id)?.action(type)
}
function termIntegration(tab: Tab, info: Integration) {
  tab.integrated = info.available
  tab.running = info.running
  if (!info.running && tab.alert) {
    tab.alert = false
    if (info.finished)
      alertFinished(tab, info.code == null ? tr('命令已结束') : tr('命令已结束，退出码 {0}', info.code))
  }
}
function alertFinished(tab: Tab | undefined, label: string, batch?: string) {
  if (tab && !visibleTerm(tab)) tab.attention = true
  tell(label)
  showNotification(label, () => {
    if (tab && tabs.value.includes(tab)) active.value = tab.id
    if (batch) openBatch(batch)
  })
}
watch(
  [active, side],
  () => {
    ++focusEpoch
    ++intakeKey
    if (current.value) current.value.attention = false
    if (dock.value) cancelDock()
    termDownload.value = undefined
    dropTerminal.value = ''
  },
  { flush: 'sync' },
)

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
  ...(!android.value ? [{ label: '同步文件夹…', icon: ArrowRightLeft, action: 'syncFolder' }] : []),
  ...(caps.value.pasteLocalFiles ? [{ label: '粘贴', icon: Copy, action: 'paste' }] : []),
  ...(selected.value.length && caps.value.copyDownloadedFiles
    ? [{ label: '下载后复制…', icon: ClipboardPaste, action: 'after' }]
    : []),
  ...(dual.value ? [{ label: '比较当前目录', icon: ArrowRightLeft, action: 'compare' }] : []),
  { label: '搜索子目录', icon: Search, action: 'search' },
  ...(!android.value ? [{ label: '上传文件夹…', icon: FolderUp, action: 'folder' }] : []),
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

function resetFileSelection(view: View) {
  view.selected = []
  view.anchor = ''
}
function changeQuery(view: View) {
  resetFileSelection(view)
  const list = lists.get(view)
  if (list) list.scrollTop = 0
}
function toggleSearch() {
  searchShown.value = !searchShown.value
  if (searchShown.value) nextTick(() => paneInput('.ks-filequery input')?.focus())
  else {
    host.value.filter = ''
    changeQuery(host.value)
    restoreFocus()
  }
}

function pick(x: Entry, e: MouseEvent | KeyboardEvent) {
  if (ignoreClick && e instanceof MouseEvent && e.detail > 0) return
  if (android.value && x.dir && e instanceof MouseEvent) return openEntry(x)
  const h = host.value,
    n = x.name
  const range = e.shiftKey && (e instanceof MouseEvent || e.key.length > 1)
  const i = range && h.anchor ? rows.value.findIndex((r) => r.name === h.anchor) : -1
  const j = i >= 0 ? rows.value.indexOf(x) : -1
  if (i >= 0 && j >= 0) h.selected = rows.value.slice(Math.min(i, j), Math.max(i, j) + 1).map((r) => r.name)
  else if (e.ctrlKey || e.metaKey)
    h.selected = h.selected.includes(n) ? h.selected.filter((v) => v !== n) : [...h.selected, n]
  else h.selected = [n]
  if (i < 0) h.anchor = n
}
async function focusFile(index: number, event: KeyboardEvent, pageStep = 0) {
  const view = host.value
  const entry = rows.value[index]
  if (!entry || view.loading || view.error) return
  const request = view.request
  if (event.shiftKey && !view.anchor) view.anchor = view.selected[0] || entry.name
  pick(entry, event)
  windowsForFiles.get(view)?.reveal(index, false, pageStep)
  await nextTick()
  if (view !== host.value || request !== view.request || !idleForTransfer()) return
  Array.from(lists.get(view)?.querySelectorAll<HTMLElement>('[data-file]') ?? [])
    .find((el) => el.dataset.file === entry.name)
    ?.focus({ preventScroll: true })
}
let typeAhead: { request: number; time: number; prefix: string } | undefined
watch(host, () => {
  typeAhead = undefined
})
function fileKeys(e: KeyboardEvent) {
  // Escape belongs to the drag while a pointer is captured. Retain the batch for a retry.
  if (
    outgoing ||
    e.defaultPrevented ||
    e.isComposing ||
    e.keyCode === 229 ||
    busy.value ||
    !idleForTransfer()
  )
    return
  const target = e.target as HTMLElement
  if (!target.matches('.ks-list, .ks-entry') || e.ctrlKey || e.altKey) return
  const view = host.value
  const entries = rows.value
  const name = target.dataset.file || view.selected.at(-1)
  const at = name ? entries.findIndex((x) => x.name === name) : -1
  if (mac && e.metaKey && e.key === 'ArrowDown' && at >= 0) {
    e.preventDefault()
    if (!e.repeat) openEntry(entries[at])
    return
  }
  if (e.metaKey) return
  const page = windowsForFiles.get(view)?.pageLength() || 10
  let index = nextFileIndex(e.key, at, entries.length, page)
  if (e.key === 'Enter' && at >= 0) {
    e.preventDefault()
    if (e.repeat || view.loading || view.error) return
    if (mac) {
      view.selected = [entries[at].name]
      action('rename')
    } else openEntry(entries[at])
    return
  }
  if (e.key === 'Escape' && view.selected.length) {
    e.preventDefault()
    resetFileSelection(view)
    return
  }
  if (e.key.length === 1 && e.key !== ' ' && entries.length) {
    const now = performance.now()
    const letter = e.key.toLowerCase()
    const previous = typeAhead?.request === view.request && now - typeAhead.time < 750 ? typeAhead.prefix : ''
    const prefix = previous === letter ? letter : previous + letter
    const base = prefix.length === 1 ? at + 1 : Math.max(0, at)
    typeAhead = { request: view.request, time: now, prefix }
    for (let n = 0; n < entries.length; n++) {
      const i = (base + n) % entries.length
      if (entries[i].name.toLowerCase().startsWith(prefix)) {
        index = i
        break
      }
    }
  } else typeAhead = undefined
  if (index < 0) return
  e.preventDefault()
  const step = e.key === 'PageUp' ? -page : e.key === 'PageDown' ? page : 0
  void focusFile(index, e, step)
}
function queryKeys(e: KeyboardEvent) {
  if (
    e.isComposing ||
    e.keyCode === 229 ||
    !rows.value.length ||
    e.repeat ||
    busy.value ||
    host.value.loading ||
    host.value.error
  )
    return
  if (e.key === 'Enter' || e.key === 'ArrowDown') {
    e.preventDefault()
    if (e.key === 'Enter' && rows.value.length === 1) openEntry(rows.value[0])
    else void focusFile(0, e)
  }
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
  if (!row) resetFileSelection(host.value)
  else if (!selected.value.includes(row.dataset.file!)) {
    host.value.selected = [row.dataset.file!]
    host.value.anchor = row.dataset.file!
  }
  menuOwner = { view: host.value, rev: host.value.request, selected: [...selected.value], element: row }
}

function focusSearch() {
  if (android.value) return phoneFrame.value?.focusSearch()
  folded.value = false
  mobileNav.value = true
  nextTick(() => sidebarSearch.value?.select())
}
const searchResults = computed(() => (sidebarQuery.value.trim() ? groups.value.flatMap(matches) : []))
const highlightedHost = ref('')
function highlightHost(h: Host) {
  focusedHost.value = h.id
  highlightedHost.value = h.id
}
const searchResult = computed(
  () => searchResults.value.find((h) => h.id === highlightedHost.value) || searchResults.value[0],
)
watch(
  sidebarQuery,
  () => {
    highlightedHost.value = ''
  },
  { flush: 'sync' },
)
function searchKeys(e: KeyboardEvent) {
  if (e.isComposing || e.keyCode === 229) return
  const result = searchResult.value
  if (result && !e.altKey && !e.ctrlKey && !e.metaKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
    e.preventDefault()
    const list = searchResults.value
    const index = (list.indexOf(result) + (e.key === 'ArrowUp' ? -1 : 1) + list.length) % list.length
    highlightedHost.value = list[index].id
    nextTick(() => document.querySelector('.ks-server.current')?.scrollIntoView({ block: 'nearest' }))
  } else if (e.key === 'Enter' && result && !e.repeat) {
    e.preventDefault()
    void open(result, e.shiftKey !== behavior.openFiles)
  } else if (e.key === 'Enter' && !e.repeat && quickHost.value) {
    e.preventDefault()
    quickConnect()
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
  actions.push({ title: tr('迁移主机配置'), icon: Copy, run: openProfileTransfer })
  if (!android.value) actions.push({ title: tr('新建窗口'), icon: CopyPlus, run: () => newWindow() })
  if (!android.value && palette.value)
    for (const [id, generation] of generations) {
      const data = monitorCache.get(generation)
      const h = tabs.value.find((t) => t.h.id === id && !t.ended)?.h
      if (!h || !data?.last) continue
      const mem = monitorMemory(data.last)
      const cpu = data.rate.cpu
      const time = new Date(performance.timeOrigin + data.last.time).toLocaleTimeString()
      actions.push({
        title: tr('主机状态') + ' · ' + h.name,
        detail:
          'CPU ' +
          (cpu == null ? '—' : Math.round(cpu) + '%') +
          ' · RAM ' +
          (mem ? Math.round(mem.percent) + '%' : '—') +
          ' · ' +
          time,
        icon: Activity,
        run: () => viewStatus(h),
      })
    }
  if (canStore.value) actions.push({ title: tr('保存工作区'), icon: Columns2, run: saveWorkspace })
  if (workspaces.value.length)
    actions.push({ title: tr('打开工作区'), icon: FolderOpen, run: () => showLibrary('workspace') })
  actions.push(
    { title: tr('新建命令片段'), icon: FileCode2, run: newSnippet },
    { title: tr('管理收藏和片段'), icon: Star, run: () => showLibrary() },
  )
  for (const item of savedItems.value) {
    actions.push({
      title: item.name,
      detail: itemSummary(item),
      icon: item.data.kind === 'place' ? Star : item.data.kind === 'snippet' ? FileCode2 : Columns2,
      run: () => activateRecord(item),
    })
  }
  if (fileTab.value && host.value.path) {
    if (!android.value)
      actions.push({ title: tr('同步文件夹…'), icon: ArrowRightLeft, run: () => openSync(host.value.path) })
    if (!temporary(host.value))
      actions.push({ title: tr('收藏当前目录'), icon: Star, run: () => savePlace(host.value.path) })
    if (dual.value) {
      actions.push({ title: tr('比较当前目录'), icon: ArrowRightLeft, run: compare })
      if (!temporary(host.value))
        actions.push({
          title: tr('保存这组双栏'),
          icon: Columns2,
          run: () => savePlace(fileTab.value!.h.path, true),
        })
    }
    const last = recent.get(host.value.id)?.find((p) => p !== host.value.path)
    if (last) actions.push({ title: tr('上次目录'), detail: last, icon: FolderOpen, run: () => nav(last) })
  }
  const term = splitTerm.value ?? (t?.id.startsWith('t') ? t : undefined)
  if (term?.ready && !term.ended && !offline.has(term.h.id)) {
    const add = (title: string, type: TermAction, icon = Terminal) =>
      actions.push({ title, icon, run: () => termRequest(term, type) })
    add(tr('从当前目录下载…'), 'download', ArrowDownToLine)
    add(tr('上传到当前目录…'), 'upload', ArrowUpFromLine)
    add(tr('快速选取'), 'quick', Search)
    actions.push({
      title: tr('打开或恢复 tmux 会话'),
      detail: 'tmux new-session -A -s easeshell',
      icon: Terminal,
      run: () => prepareInsert(term, 'tmux new-session -A -s easeshell'),
    })
    if (term.integrated) {
      add(tr('上一条命令'), 'previous', ArrowUp)
      add(tr('下一条命令'), 'next', ArrowDown)
      add(tr('复制本段输出'), 'output', Copy)
      if (term.running) add(term.alert ? tr('取消命令提醒') : tr('命令结束时提醒我'), 'alert', Info)
    }
  }
  if (fileTab.value?.h.path) actions.push({ title: tr('搜索子目录'), icon: Search, run: searchBelow })
  if (t && temporary(t.h))
    actions.push({ title: tr('保存为主机…'), icon: Plus, run: () => saveTemporary(t.h) })
  if (t && !t.pending && !offline.has(t.h.id)) {
    if (!android.value && generations.has(t.h.id))
      actions.push({ title: tr('主机状态'), icon: Activity, run: () => viewStatus(t.h) })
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
      detail: mac ? '⌘ Shift T' : 'Ctrl Shift T',
      icon: Terminal,
      run: () => open(t.h, false, true),
    })
  }
  for (const tab of tabs.value) {
    const file = tab.id.startsWith('f')
    actions.push({
      title: tabLabel(tab.id, tab.h),
      detail: tr('切换标签') + ' · ' + (file ? 'SFTP' : 'SSH') + ' · ' + endpoint(tab.h),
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
      title: !dark.value ? tr('深色模式') : tr('浅色模式'),
      icon: !dark.value ? Moon : Sun,
      run: () => {
        mode.value = !dark.value ? 'dark' : 'light'
      },
    },
    {
      title: tr('设置'),
      icon: Settings,
      detail: mac ? '⌘ ,' : 'Ctrl ,',
      run: openSettings,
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
function openSettings() {
  if (android.value) phonePage.value = 'settings'
  else settingsOpen.value = true
}
function workspaceKeys(e: KeyboardEvent) {
  if (document.querySelector('dialog[open]')) return
  if (e.key === 'Escape' && readingPaste && !e.isComposing) {
    ++intakeKey
    e.preventDefault()
    e.stopPropagation()
    return
  }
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
  if (!e.shiftKey && key === ',') perform = openSettings
  else if (e.shiftKey && key === 'p')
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
  if (palette.value || dock.value || termDownload.value || (e.defaultPrevented && e.key !== 'Escape')) return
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

  const target = e.target as HTMLElement
  if (e.keyCode === 229 || target?.closest('dialog[open],[role=menu],[role=dialog]')) return
  if (target?.closest('.ks-nav') && e.key === 'F5') {
    e.preventDefault()
    if (!e.repeat) refreshHosts()
    return
  }
  if (
    target?.closest('.ks-terminal-pane,input,textarea,[contenteditable=true]') &&
    e.key.toLowerCase() === 'k'
  )
    return
  const cmd = e.ctrlKey || e.metaKey
  if (cmd && !e.altKey && e.key.toLowerCase() === 'k') {
    e.preventDefault()
    if (!e.repeat) focusSearch()
    return
  }
  if (
    isFiles.value &&
    !target?.closest('input,textarea,select,[contenteditable=true],.ks-nav,.ks-titlebar,.ks-terminal-pane')
  ) {
    const h = host.value,
      key = e.key.toLowerCase()
    const simple = !cmd && !e.altKey && !e.shiftKey
    let perform: (() => unknown) | undefined
    if (e.shiftKey && !cmd && !e.altKey && key === 'f10') perform = () => requestAnimationFrame(keyboardMenu)
    else if (simple && key === 'f5') perform = () => action('refresh')
    else if (simple && key === 'f2' && h.selected.length === 1) perform = () => action('rename')
    else if (((simple && key === 'delete') || (mac && e.metaKey && key === 'backspace')) && h.selected.length)
      perform = () => action('remove')
    else if (e.altKey && !cmd && !e.shiftKey && (key === 'arrowleft' || key === 'arrowright'))
      perform = () => history(key === 'arrowleft' ? 'past' : 'future')
    else if (
      (simple && !mac && key === 'backspace') ||
      ((e.altKey || (mac && e.metaKey)) && key === 'arrowup')
    )
      perform = () => nav(h.path.slice(0, h.path.lastIndexOf('/')) || '/')
    else if (cmd && !e.altKey) {
      if (key === 'n' && e.shiftKey) perform = () => action('mkdir')
      else if (key === 'c' && e.shiftKey && h.selected.length && caps.value.pasteRemoteIntoOs)
        perform = () => exportFiles()
      else if (!e.shiftKey) {
        if (key === 'v' && caps.value.pasteLocalFiles) perform = () => action('paste')
        if (key === 'c' && h.selected.length) perform = remoteCopy
        if (key === 'a') perform = () => (h.selected = rows.value.map((x) => x.name))
        if (key === 'l') perform = () => action('path')
        if (key === 'f') perform = toggleSearch
      }
    }
    if (perform) {
      e.preventDefault()
      if (!e.repeat && !busy.value) perform()
      return
    }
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
  sourceStamp?: number
  targetPath?: string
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
  const items = kind === 'create' ? [] : selectedEntries(view)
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
  if (c.sourceStamp != null) {
    await unchanged(c.sourceStamp)
    if (!validPlan?.()) throw new Error('目标已切换，请重新选择')
  }
  if (host.value !== view || view.path !== (c.targetPath ?? dir) || hasJob(view))
    throw new Error('目录已变化，请重新选择')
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
    await load(view, c.targetPath ?? dir)
    await refreshPeer(view, destination)
    const reason = String(e)
    throw new Error(
      message(reason) === reason && !/[\u4e00-\u9fff]/.test(reason)
        ? '操作未完成，请检查目录和权限。已完成的更改会保留。'
        : reason,
    )
  }
  await load(view, c.targetPath ?? dir)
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
  if (kind === 'queue') transferRecords.value = unfinishedTransfers()
}
let returnAfterModal: string | undefined
function afterModal(event: Event) {
  if (returnAfterModal === undefined) return
  event.preventDefault()
  restoreFocus(returnAfterModal)
  returnAfterModal = undefined
}
function closeModal() {
  if (busy.value) return
  if (modal.value === 'login' && temporary(draft.value) && !connected(draft.value)) {
    void invoke('discard_temporary', { id: draft.value.id }).catch(tell)
  }
  followPlace = undefined
  recordBody.value = ''
  params.value = {}
  insertPath.value = ''
  insertTo = undefined
  const returnTab = flow.value?.tab
  if (returnTab || modal.value === 'queue') {
    returnAfterModal = returnTab ?? ''
    restoreFocus(returnTab)
  }
  change.value = undefined
  validPlan = undefined
  if (flow.value) release(flow.value.items)
  flow.value = undefined
  secret.value = ''
  modal.value = ''
  problem.value = ''
}
function edit(h?: Host) {
  resetSecret()
  saved.value = false
  draft.value = h ? { ...h } : newHost()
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
  tab.cwd = tab.transferDir = undefined
  tab.running = tab.alert = tab.integrated = false
  tab.id = 't' + crypto.randomUUID()
  tab.ended = ''
  tab.ready = false
  active.value = tab.id
}
async function open(
  h: Host,
  file = behavior.openFiles,
  extra = false,
  retry?: Tab,
  credentials?: { secret: string; remember: boolean },
) {
  if (busy.value) return
  cancelReconnect()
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
      if (retry?.pending) return realize(retry, h)
      if (retry?.id.startsWith('f')) await load(retry.h, retry.h.path || '.')
      else if (retry) restartTab(retry)
      else openTab(h, file, extra)
      return
    }
    if (hasJob(h)) return tell('请先核对当前传输状态，再重新连接')
  } else {
    busy.value = true
    try {
      const found = (await readLive()).find(([p]) => p.id === h.id)
      if (found?.[2]) {
        if (found[0].revision !== h.revision) return tell('主机配置已更改，请先断开原连接')
        busy.value = false
        return openTab(found[0], file, extra)
      }
      if (found?.[3]) return tell('当前连接仍有传输，请稍后重试')
    } catch (e) {
      tell(e)
      return
    } finally {
      busy.value = false
    }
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
  autoLogin.value = true
  const progressTimer = window.setTimeout(() => (showProgress.value = true), 500)
  show('login')
  try {
    const [identity, known, stored] = await invoke<[string, boolean, boolean]>('probe', {
      id: h.id,
      via: viaHosts.get(h.id) ?? null,
    })
    pin.value = identity
    trusted.value = known
    canUseSaved.value = known && !!stored
    saved.value = canUseSaved.value && !secret.value
    const linkedKey = h.auth === 'key' && h.keyPath && !android.value
    if (known && (saved.value || secret.value || h.auth === 'agent' || linkedKey)) {
      busy.value = false
      await submit()
    }
  } catch (e) {
    resetSecret()
    problem.value = String(e)
  } finally {
    clearTimeout(progressTimer)
    showProgress.value = false
    autoLogin.value = false
    busy.value = false
    if (modal.value === 'login') nextTick(() => secretField.value?.focus())
  }
}
let nextOrdinal = 0
const renamingTab = ref('')
function tabById(id: string) {
  return tabs.value.find((t) => t.id === id)
}
function tabLabel(id: string, h: Host) {
  return tabById(id)?.title || h.name + suffix(id, h)
}
function renameTab(id: string, h: Host) {
  renamingTab.value = id
  show('renameTab')
  newName.value = tabLabel(id, h)
}
function togglePin(id: string) {
  const t = tabById(id)
  if (t) t.pinned = !t.pinned
}
function resetTitle(id: string) {
  const t = tabById(id)
  if (t) t.title = undefined
}
async function closeOthers(id: string) {
  if (busy.value || editor.value || !tabById(id)) return
  active.value = id
  for (const t of [...tabs.value]) {
    if (t.id !== id && !t.pinned && !hasJob(t.h)) await closeTabs(t.h, t.id)
  }
}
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
  if (android.value) phonePage.value = 'work'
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
  const view = reactive({ ...h, ...newFolder() })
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
  cancelReconnect()
  if ((!id || id.startsWith('f') || !tabs.value.some((t) => t.h.id === h.id && t.id !== id)) && hasJob(h)) {
    action('queue')
    tell('请等待任务结束或取消传输')
    return
  }
  const closing = (t: Tab) => (id ? t.id === id : t.h.id === h.id)
  const remaining = tabs.value.filter((t) => !closing(t))
  const index = tabs.value.findIndex((t) => t.id === active.value)
  if (connected(h) && !remaining.some((t) => !t.pending && t.h.id === h.id)) {
    busy.value = true
    try {
      await invoke('disconnect', { id: h.id })
      generations.delete(h.id)
      lastTerm.delete(h.id)
      recent.delete(h.id)
      offline.delete(h.id)
    } catch (e) {
      tell(e)
      return
    } finally {
      busy.value = false
    }
  }
  for (const tab of tabs.value) {
    if (closing(tab)) views(tab).forEach(cancelBrowse)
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
  cancelBrowse(h)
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
    resetFileSelection(h)
    const el = lists.get(h)
    if (el) {
      if (el.contains(document.activeElement) && document.activeElement?.matches('[data-file]'))
        el.focus({ preventScroll: true })
      el.scrollTop = 0
    }
  }
  if (behavior.recentDirs)
    recent.set(h.id, [p, ...(recent.get(h.id) || []).filter((s) => s !== p)].slice(0, 12))
  // A listing is immutable until replaced by the next SFTP response.
  h.entries = markRaw(items)
  if (h.selected.length) {
    const names = new Set(items.map((e) => e.name))
    h.selected = h.selected.filter((name) => names.has(name))
    if (!names.has(h.anchor)) h.anchor = ''
  }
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
    const listing = await browseDirectory(h, h.id, path)
    if (!listing || n !== h.request) return
    setDirectory(h, ...listing, via)
    return h.request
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
const linkedFolders = ref<{ left: View; right: View; roots: [string, string] }>()
function toggleLinkedFolders() {
  if (linkedFolders.value) {
    linkedFolders.value = undefined
    syncEpoch++
    return
  }
  const left = fileTab.value?.h
  const right = fileTab.value?.right
  if (left?.path && right?.path && !left.error && !right.error && !left.loading && !right.loading)
    linkedFolders.value = { left, right, roots: [left.path, right.path] }
}
watch([active, dual], () => {
  linkedFolders.value = undefined
})
// Capture both roots and the peer's revision before the first request starts.
// A late source reply must never take over a pane that was navigated independently.
function linkedNavigation() {
  const source = host.value
  const peer = other.value
  const link = linkedFolders.value
  if (!peer || !link) return
  const peerRequest = peer.request
  return async (request?: number) => {
    if (
      linkedFolders.value !== link ||
      source !== host.value ||
      source.error ||
      source.request !== request ||
      peer !== other.value ||
      peer.loading ||
      peer.request !== peerRequest
    )
      return
    const left = source === link.left
    if ((left ? link.right : link.left) !== peer) return
    const root = link.roots[left ? 0 : 1]
    const prefix = root.endsWith('/') ? root : root + '/'
    if (source.path !== root && !source.path.startsWith(prefix)) {
      toggleLinkedFolders()
      return
    }
    const relative = source.path === root ? '' : source.path.slice(prefix.length)
    const peerRoot = link.roots[left ? 1 : 0]
    const target = relative ? join(peerRoot, relative) : peerRoot
    if (target !== peer.path) await syncFolder(peer, target, undefined, source.path)
  }
}
async function nav(p: string, via?: 'past' | 'future') {
  const follow = linkedNavigation()
  if (fileTab.value) fileTab.value.follow = false
  const request = await load(host.value, p, via)
  await follow?.(request)
}
function history(v: 'past' | 'future') {
  const p = host.value[v].at(-1)
  if (p) void nav(p, v)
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
    if (android.value) {
      phonePage.value = 'transfers'
      return
    }
    highlightedBatch.value = ''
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
    changeQuery(host.value)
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
  const view = host.value
  const first = selectedEntries(view)[0]
  const folder = first?.dir ? join(view.path, first.name) : view.path
  if (kind === 'open' && first) return openEntry(first)
  if (kind === 'current') return void copyPath(view.path)
  if (kind === 'copyName') return void copyPath(view.selected.join('\n'))
  if (kind === 'relative') return void copyPath(view.selected.map((name) => './' + name).join('\n'))
  if (kind === 'remote') return void remoteCopy()
  if (kind === 'explorer') return void exportFiles()
  if (kind === 'after') return void choose('download', false, true)
  if (kind === 'pasteInto') return void pasteObjects(view, undefined, folder)
  if (kind === 'other') return showOther(folder)
  if (kind === 'compare') return compare()
  if (kind === 'syncFolder') return openSync(folder)
  if (kind === 'bookmark') return savePlace(folder)
  if (kind === 'search') return searchBelow()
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
  for (const { token } of items) if (token) void invoke('release', { token })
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

async function preview(
  h: View,
  p: string,
  kind: string,
  choices: Choice[],
  entries: Entry[] = [],
  extra: Partial<Flow> = {},
  guard = stage(h),
) {
  if (!choices.length) return
  const up = kind !== 'download'
  const rejected = [...(extra.rejected || []), ...rejectedItems(choices)]
  choices = choices.filter((c) => !!c.token && !c.rejected)
  if (!choices.length) {
    tell('请先将文件保存到本机，或选择文件上传')
    return
  }
  if (!up && entries.length !== choices.length) {
    release(choices)
    tell('请缩小选择范围')
    return
  }
  const items = choices.map((c, i) => (up ? c : { ...entries[i], token: c.token }))
  busy.value = true
  try {
    const [actual, existing] = up
      ? await invoke<[string, Entry[]]>('browse', { id: h.id, path: p })
      : ([
          p,
          await invoke<Existing[]>('conflicts', { token: choices[0].token, names: items.map((x) => x.name) }),
        ] as const)
    if (!guard() || modal.value || editor.value || settingsOpen.value || importing.value || palette.value)
      throw new Error('目标已切换，请重新选择')
    await unchanged(extra.stamp)
    if (!guard() || actual !== p) throw new Error('目录已变化，请重新选择')
    skipExisting.value = behavior.skipExisting
    const f: Flow = {
      existing,
      h,
      p,
      up,
      items,
      tab: active.value,
      destination: up ? undefined : choices[0].name,
      ...extra,
      rejected,
    }
    if (
      !behavior.confirmUploads &&
      (kind === 'drop' || kind === 'paste') &&
      !extra.cut &&
      !rejected.length &&
      simpleUpload(choices, existing as Entry[], h.production)
    ) {
      await commitBatch(f, false, guard)
      validPlan = undefined
      return
    }
    flow.value = f
    validPlan = guard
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
    !caps.value.dragRemoteToOs ||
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
  if (e.altKey && caps.value.pasteRemoteIntoOs && canExport(selectedEntries(d.view))) {
    stopOutbound()
    void exportFiles(true)
  }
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
  await copyBatch([job])
}
async function choose(kind: string, external = false, copyAfter = false) {
  if (busy.value || !idleForTransfer()) return
  const h = host.value,
    p = h.path,
    guard = stage(h)
  if (kind === 'paste') return pasteObjects(h)
  const all = selectedEntries(h)
  const entries = all.filter((e) => e.dir || e.regular)
  const rejected =
    kind === 'download'
      ? all.filter((e) => !e.dir && !e.regular).map((e) => e.name + ' · ' + tr('不支持链接和特殊文件'))
      : []
  if (kind === 'download' && !entries.length) return tell('不支持链接和特殊文件')
  if (android.value && kind === 'download' && (entries.length !== 1 || !entries[0].regular))
    return tell('手机端每次请选择一个普通文件')
  busy.value = true
  try {
    const copyStamp = copyAfter ? (await invoke<Formats>('paste_formats')).stamp : undefined
    const choices = await invoke<Choice[]>(external ? 'drop_target' : 'choose', {
      kind,
      count: entries.length,
    })
    if (!guard() || !idleForTransfer()) {
      release(choices)
      tell('目录已变化，请重新选择')
      return
    }
    await preview(h, p, kind === 'shared' ? 'upload' : kind, choices, entries, { copyStamp, rejected }, guard)
  } catch (e) {
    tell(e)
  } finally {
    if (kind === 'shared') void documents()
    busy.value = false
  }
}
const planned = computed(() => (flow.value ? planItems(flow.value, skipExisting.value) : []))
const capacity = ref<number | null>(),
  checkingSpace = ref(false)
const plannedStats = computed(() => fileStats(planned.value))
function fileSummary(stats: ReturnType<typeof fileStats>, selection = false) {
  const { count, folders, unknown, skipped, bytes } = stats
  const parts: string[] = []
  if (count || !skipped) {
    const quantity = countLabel(count > 0 && folders === count ? '文件夹' : '项', count)
    parts.push(selection ? tr('已选 {0}', quantity) : quantity)
    if (!unknown && count > folders) {
      const size = displaySize(bytes)
      parts.push(folders ? tr('文件合计 {0}', size) : size)
    }
  }
  if (skipped) parts.push(tr('跳过 {0}', countLabel('项', skipped)))
  return parts.join(' · ')
}
async function checkSpace() {
  const f = flow.value
  if (!f?.up || checkingSpace.value) return
  const generation = generations.get(f.h.id)
  if (!generation) return
  checkingSpace.value = true
  const available = await invoke<number | null>('upload_capacity', {
    id: f.h.id,
    generation,
    path: f.p,
  }).catch(() => null)
  if (flow.value === f) {
    checkingSpace.value = false
    capacity.value = generations.get(f.h.id) === generation ? (available ?? null) : null
  }
}
watch(flow, (f) => {
  capacity.value = undefined
  checkingSpace.value = false
  if (f?.up && monitorCache.get(generations.get(f.h.id) ?? '')?.live) void checkSpace()
})
const failed = computed(() => jobs.value.filter((j) => j.state === '失败' && !j.image && !android.value))
const hasTerminal = (j: Job) =>
  tabs.value.some(
    (t) => t.h.id === j.owner && t.id.startsWith('t') && t.ready && !t.ended && !offline.has(t.h.id),
  )
const grouped = computed(() => {
  const map = new Map<string, Job[]>()
  for (const j of jobs.value) {
    const id = j.batch || j.id
    if (!map.has(id)) map.set(id, [])
    map.get(id)!.push(j)
  }
  return map
})
const batchFailures = (job: Job) =>
  (grouped.value.get(job.batch!) || []).filter((j) => j.state === '失败' && !j.image && !android.value)
function batchCopies(job: Job) {
  const list = grouped.value.get(job.batch!) ?? []
  return caps.value.copyDownloadedFiles && !job.upload && list.length > 1 && localCopies(list).length > 0
}
async function copyError(j: Job) {
  try {
    await navigator.clipboard.writeText(safeError(message(j.message)))
    if (android.value) tell('已复制错误信息')
    else problem.value = '已复制错误信息'
  } catch {
    if (android.value) tell('无法访问剪贴板')
    else problem.value = '无法访问剪贴板'
  }
}
function removeJob(j: Job) {
  if (pending(j)) return
  release(j.entries)
  jobs.value = jobs.value.filter((item) => item !== j)
}
const summary = computed(() =>
  ['已完成', '已跳过', '失败', '部分完成', '结果待核对', '已取消']
    .map((state) => [state, jobs.value.filter((j) => j.state === state).length])
    .filter(([, n]) => n)
    .map(([s, n]) => message(String(s)) + ' ' + n)
    .join(' · '),
)

const watching = reactive(new Set<string>())
const highlightedBatch = ref('')
const completedBatches = new Set<string>()
function openBatch(batch: string) {
  if (busy.value || (!idleForTransfer() && modal.value !== 'queue')) return
  highlightedBatch.value = batch
  show('queue')
  nextTick(() =>
    document.querySelector<HTMLElement>('.ks-jobs .batch-focus')?.scrollIntoView({ block: 'nearest' }),
  )
}
async function optIn() {
  if (behavior.notifications) {
    behavior.notifications = false
    return
  }
  try {
    if (typeof Notification !== 'undefined' && (await Notification.requestPermission()) === 'granted') {
      behavior.notifications = true
      return
    }
  } catch {
    /* Keep the in-app alert if desktop permissions are unavailable. */
  }
  tell('系统通知不可用，保留应用内提醒')
}
function showNotification(label: string, click: () => void) {
  if (!behavior.notifications || typeof Notification === 'undefined' || Notification.permission !== 'granted')
    return
  try {
    const event = new Notification('EaseShell', { body: label })
    event.onclick = () => {
      event.close()
      window.focus()
      click()
    }
  } catch {
    behavior.notifications = false
  }
}
function batchAlert(j: Job) {
  if (!j.batch) return
  if (!watching.delete(j.batch)) watching.add(j.batch)
}
async function copyBatch(list: Job[], expected?: number) {
  const tokens = localCopies(list)
  if (!tokens.length) return tell('没有可复制的下载')
  try {
    const n = await invoke<number>('copy_downloads', { tokens, expected })
    const label = tr('已复制 {0} 项，可在系统文件夹粘贴', n ?? tokens.length)
    if (modal.value === 'queue') problem.value = label
    else tell(label)
  } catch (e) {
    if (modal.value === 'queue') problem.value = String(e)
    else tell(e)
  }
}
function finishBatch(j: Job) {
  const batch = j.batch
  if (!batch || completedBatches.has(batch)) return
  const list = fromBatch(jobs.value, batch)
  if (list.some(pending)) return
  completedBatches.add(batch)
  const completed = list.filter((x) => x.state === '已完成').length
  if (watching.delete(batch)) {
    const counts = ['已完成', '已跳过', '失败', '部分完成', '已取消', '结果待核对'].flatMap((state) => {
      const n = list.filter((x) => x.state === state).length
      return n ? [message(state) + ' ' + n] : []
    })
    alertFinished(
      tabs.value.find((t) => t.id === j.tab),
      counts.join(' · '),
      batch,
    )
  }
  if (j.copyStamp != null && completed) void copyBatch(list, j.copyStamp)
}
async function commitBatch(f: Flow, skip: boolean, valid: () => boolean) {
  if (!valid()) throw new Error('目标已切换，请重新选择')
  const entries = planItems(f, skip)
  const batch = crypto.randomUUID()
  const requests = entries
    .filter((x) => !x.skipped)
    .map((x) => ({ id: f.h.id, dir: f.p, name: x.name, token: x.token, skip }))
  await unchanged(f.stamp)
  if (!valid()) throw new Error('目标已切换，请重新选择')
  if (requests.length) await invoke('bind_transfers', { id: f.h.id, requests })
  if (!valid()) {
    release(f.items)
    throw new Error('目标已切换，请重新选择')
  }
  for (const entry of entries) {
    if (entry.skipped) release([entry])
    jobs.value.push({
      batch,
      tab: f.tab || active.value,
      copyStamp: f.copyStamp,
      image: f.image,
      id: crypto.randomUUID(),
      host: f.h.user + '@' + f.h.name,
      owner: f.h.id,
      revision: f.h.revision,
      upload: f.up,
      path: f.p,
      destination: f.destination,
      entries: [entry],
      skip,
      state: entry.skipped ? '已跳过' : '排队中',
      bytes: 0,
      total: entry.size || 0,
      speed: 0,
      progress: 0,
      message: '',
    })
  }
  if (!requests.length) tell('已跳过')
  else {
    const label = requests.length === 1 ? requests[0].name : countLabel('项', requests.length)
    tell(
      (f.up ? tr('上传') : tr('下载')) +
        ' ' +
        label +
        ' → ' +
        (f.up ? f.h.name + ' · ' + f.p : f.destination),
    )
    doneJob.value = jobs.value.find((j) => j.batch === batch && pending(j))
  }
  pump()
}
async function enqueue() {
  const f = flow.value!
  await commitBatch(f, skipExisting.value, validPlan ?? (() => false))
  flow.value = undefined
  validPlan = undefined
  returnAfterModal = f.tab
  restoreFocus(f.tab)
}
function retry(items: Job[]) {
  problem.value = ''
  for (const j of items) {
    const h = hostById(j.owner)
    if (!h || !canRetry(j, h) || !connected(h) || offline.has(j.owner)) {
      problem.value = '请先重新连接原主机。主机配置变更时需重新选择文件。'
      continue
    }
    if (j.batch) completedBatches.delete(j.batch)
    j.copyStamp = undefined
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
function saveLayout() {
  if (loaded)
    void writeLayout({
      layout: { ratio: ratio.value, folded: folded.value, parallel: parallel.value },
    })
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
      finishBatch(j)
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
    if (phase === 'saving') {
      j.state = '正在保存到设备'
      return
    }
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
    if (!modal.value) {
      tell((j.upload ? tr('上传完成') : tr('下载完成')) + ' · ' + result.name)
      doneJob.value = j
    }
    const page = tabs.value.find((t) => t.h.id === j.owner && t.id.startsWith('f'))
    if (j.upload && page)
      for (const h of views(page)) {
        if (h.path === j.path && !h.loading) {
          h.highlight = result.name
          await load(h, h.path)
        }
      }
  } catch (e) {
    j.message = j.image ? message(String(e)) + ' · ' + tr('请重新粘贴图片') : String(e)
    j.state = j.message.startsWith('部分完成')
      ? '部分完成'
      : j.message.includes('核对')
        ? '结果待核对'
        : j.message.includes('取消')
          ? '已取消'
          : '失败'
    if (j.state !== '失败') release(j.entries)
    tell(j.message)
  }
}
async function controlJob(j: Job, action: 'pause' | 'resume' | 'cancel') {
  if (j.state === '排队中' || j.state === '已挂起') {
    if (action === 'cancel') {
      release(j.entries)
      j.state = '已取消'
      finishBatch(j)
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
  const h = hostById(j.owner)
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
  view.anchor = name
  if (android.value) view.highlight = name
  await nextTick()
  if (host.value === view)
    windowsForFiles.get(view)?.reveal(
      rows.value.findIndex((e) => e.name === name),
      true,
    )
}
function leavePath(e: Event) {
  if (
    readingPaste &&
    !modal.value &&
    !dock.value &&
    e.target instanceof Element &&
    e.target.closest('input,select,[contenteditable=true],textarea:not(.xterm-helper-textarea)')
  )
    ++intakeKey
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
  const follow = linkedNavigation()
  let request: number | undefined
  busy.value = true
  try {
    request = await jump(host.value, pathDraft.value)
    editingPath.value = false
  } catch (e) {
    tell(e)
    paneInput('.ks-path-input input')?.select()
  } finally {
    busy.value = false
  }
  if (request !== undefined && request === host.value.request) {
    restoreFocus()
    await follow?.(request)
  }
}
async function jump(h: Host, path: string) {
  if (!path.startsWith('/') || /[\r\n\0]/.test(path)) throw new Error('请使用单行远程绝对路径')
  const origin = active.value
  const initial = host.value
  // Supersede a slow listing before looking up the new path. Otherwise a
  // late directory response can invalidate the user's newer path request.
  cancelBrowse(initial)
  initial.loading = false
  const request = ++initial.request
  const stale = () =>
    host.value !== initial ||
    host.value.id !== h.id ||
    active.value !== origin ||
    host.value.request !== request
  const [dir, name] = await invoke<[string, string]>('resolve_remote', { id: h.id, path })
  if (stale()) return
  const listing = await browseDirectory(initial, h.id, dir)
  if (!listing || stale()) return
  const [p, items] = listing
  if (name && !items.some((e) => e.name === name)) throw new Error('未找到目标，已保留当前目录')
  const page = tabs.value.find((t) => t.h.id === h.id && t.id.startsWith('f'))
  if (!page) {
    openTab(h, true, true, true)
  } else active.value = page.id
  const v = host.value
  setDirectory(v, p, items)
  const applied = v.request
  v.filter = ''
  resetFileSelection(v)
  if (name) await highlight(v, name)
  return applied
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
  tunnel: '本地端口转发',
  profileTransfer: '迁移主机配置',
  library: '保存内容',
  record: '保存',
  restore: '打开工作区',
  insert: '插入前预览',
  removeRecord: '移除此项？',
  host: '添加主机',
  temporary: '仅连接这一次',
  renameTab: '重命名标签',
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
  toPath: '转到路径…',
  download: '下载到本机',
  queue: '传输任务',
  details: '文件属性',
}
const submitLabel = computed(() => {
  if (busy.value) return tr('处理中…')
  if (change.value) return tr(changeLabels[change.value.kind][1])
  switch (modal.value) {
    case 'toPath':
      return tr('转到路径')
    case 'record':
      return tr('保存')
    case 'profileTransfer':
      return tr('导入')
    case 'tunnel':
      return tunnelPort.value ? tr('停止转发') : tr('启动转发')
    case 'restore':
      return tr('打开布局')
    case 'insert':
      return useShell.value === 'copy' ? tr('复制') : tr('插入终端')
    case 'removeRecord':
      return tr('移除')
    case 'temporary':
      return tr('连接')
    case 'renameTab':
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
    if (kind === 'tunnel') {
      await tunnel(h, true)
      if (tunnelPort.value) return
    } else if (kind === 'profileTransfer') {
      const candidates = profilePreview.value?.candidates
      if (!candidates?.length) return
      const count = await invoke<number>('import_profiles', { profiles: candidates, group: '' })
      profileText.value = ''
      await reload()
      tell(tr('已导入 {0} 台主机', count))
    } else if (kind === 'record') {
      await saveRecord()
    } else if (kind === 'removeRecord') {
      await invoke('remove_item', { id: record.value!.id })
      await readLibrary()
      tell('已移除')
    } else if (kind === 'restore') {
      restoreGroup(record.value!)
    } else if (kind === 'insert') {
      await insertCommand()
      recordBody.value = ''
      params.value = {}
      insertPath.value = ''
      insertTo = undefined
    } else if (kind === 'renameTab') {
      const tab = tabs.value.find((t) => t.id === renamingTab.value)
      if (!tab || !newName.value.trim() || /[\x00-\x1f\x7f]/.test(newName.value))
        throw new Error('标签名称不能为空')
      tab.title = newName.value.trim()
    } else if (kind === 'host' || kind === 'temporary') {
      const target = connectionInput(h.address)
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
      if (kind === 'temporary') {
        const temp = await invoke<Host>('temporary_host', { host: { ...h, keyPath: null } })
        busy.value = false
        sidebarQuery.value = ''
        await open(temp, behavior.openFiles, false, undefined, { secret: secret.value, remember: false })
        return
      }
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
          behavior.openFiles,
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
      draftIdentities.set(h.id, JSON.stringify([h.id, h.address, h.port, h.user, login.pin]))
      await readLive().catch(tell)
      const profile = hosts.value.find((v) => v.id === h.id)
      if (profile) profile.lastUsed = Date.now()
      offline.delete(h.id)
      if (warning) tell(warning)
      const retry = tabs.value.find((t) => t.id === replacing && t.h.id === h.id)
      for (const tab of tabs.value.filter((t) => !t.pending && t.h.id === h.id)) {
        if (tab.id.startsWith('f')) {
          tab.follow = false
          for (const h of views(tab)) {
            h.selected = []
            void load(h, h.path || '.')
          }
        } else tab.ended ||= '旧连接已结束'
      }
      if (retry?.pending) realize(retry, h)
      else if (retry?.id.startsWith('t')) restartTab(retry)
      else openTab(h, wantFiles.value)
      if (followPlace) {
        const item = followPlace
        followPlace = undefined
        if (item.data.kind === 'place' && sameProfile(item.data.host, h)) await goPlace(item)
      }
    } else if (kind === 'change') {
      await submitChange()
      change.value = undefined
    } else if (kind === 'mkdir') {
      const target = host.value
      await invoke('mkdir', { id: target.id, dir: target.path, name: newName.value.trim() })
      await load(target, target.path)
      await refreshPeer(target, target.path)
    } else if (kind === 'toPath') {
      await jump(host.value, promptPath.value)
    } else if (flow.value) {
      await enqueue()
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
  if (reconnecting.value && reconnecting.value !== active.value) cancelReconnect()
  if (android.value) {
    if (!active.value) phonePage.value = 'hosts'
    else if (phonePage.value !== 'sessions') phonePage.value = 'work'
  }
  syncEpoch++
  stopOutbound()
  dropPath.value = ''
  focusedHost.value = host.value.id
  editingPath.value = false
  if (offline.has(host.value.id)) dropTerminal.value = ''
  if (isFiles.value) nextTick(() => lists.get(host.value)?.focus({ preventScroll: true }))
  if (active.value.startsWith('t')) lastTerm.set(host.value.id, active.value)
  searchShown.value = !!host.value.filter
  nextTick(() => {
    showActiveTab()
  })
})
const dragCount = ref(0)
let incoming: { tab: string; dirs: Map<string, number>; snapshots: Map<View, number> } | undefined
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
  window.addEventListener('pagehide', flushTransfers)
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
    caps.value = (await invoke<Capabilities>('exchange_capabilities').catch(() => none)) || none
    if (!android.value) {
      off.push(desktopGuard())
      const live = await readLive().catch(() => [])
      for (const [h, , alive] of live) if (alive && !connected(h)) openTab(h, false, true)
      if (live.some((v) => v[2])) tell('已恢复连接，新终端已打开')
      const start = await invoke<string | null>('initial_host').catch(() => null)
      const profile = hosts.value.find((h) => h.id === start)
      if (profile) void open(profile, false)
    }
    if (android.value) {
      document.documentElement.classList.add('phone')
      const fit = () =>
        document.documentElement.style.setProperty(
          '--phone-height',
          inputHeight(window.innerHeight, window.visualViewport?.height) + 'px',
        )
      fit()
      window.addEventListener('resize', fit)
      window.visualViewport?.addEventListener('resize', fit)
      window.addEventListener('ease-back', phoneBack)
      await documents()
      window.addEventListener('focus', foreground)
      document.addEventListener('visibilitychange', foreground)
      off.push(() => {
        window.removeEventListener('resize', fit)
        window.visualViewport?.removeEventListener('resize', fit)
        window.removeEventListener('ease-back', phoneBack)
        document.documentElement.classList.remove('phone')
        document.documentElement.style.removeProperty('--phone-height')
        window.removeEventListener('focus', foreground)
        document.removeEventListener('visibilitychange', foreground)
      })
    }
    savedItems.value = (await invoke<SavedItem[]>('saved_items').catch(() => [])) ?? []
    off.push(
      await listen('ease-leave', () => {
        incoming = undefined
        dropTerminal.value = ''
        dropPath.value = ''
      }),
    )
    off.push(
      await listen<number>('ease-enter', ({ payload }) => {
        incoming = {
          tab: active.value,
          dirs: new Map(tabs.value.filter(visibleTerm).map((t) => [t.id, t.directoryRevision ?? 0])),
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
          const termBox = el?.closest<HTMLElement>('[data-terminal]')
          const t = termBox ? tabs.value.find((t) => t.id === termBox.dataset.terminal) : undefined
          const start = incoming
          if (data) incoming = undefined
          dropTerminal.value = ''
          dropPath.value = ''
          const discard = () => {
            if (data?.Ok) release(data.Ok)
          }
          if (
            !idleForTransfer() ||
            busy.value ||
            readingPaste ||
            !el ||
            el.closest(
              'input,button:not([data-file]),select,[contenteditable=true],[role=menu],[role=dialog]',
            ) ||
            (start && start.tab !== active.value)
          )
            return discard()
          if (t && el.closest('.ks-pty')) {
            if (
              !visibleTerm(t) ||
              t.ended ||
              !t.ready ||
              offline.has(t.h.id) ||
              (start && start.dirs.get(t.id) !== (t.directoryRevision ?? 0))
            )
              return discard()
            if (!data) dropTerminal.value = t.id
            else if (data.Err) tell(data.Err)
            else if (data.Ok) {
              focusPane(t)
              void receiveObjects(t.h, t.transferDir || '', 'drop', data.Ok, stage(t.h, t), t)
            }
            return
          }
          if (!pane || !isFiles.value || !el.closest('.ks-columnarea')) return discard()
          const target = panels.value[Number(pane.dataset.pane)]?.view
          if (
            !target ||
            target.loading ||
            target.error ||
            !target.path ||
            offline.has(target.id) ||
            (start && start.snapshots.get(target) !== target.request)
          )
            return discard()
          const paneIndex = Number(pane.dataset.pane)
          const n = el.closest<HTMLElement>('[data-file]')?.dataset.file
          const p =
            n && target.entries.some((e) => e.dir && e.name === n) ? join(target.path, n) : target.path
          if (!data) {
            dropPane.value = paneIndex
            dropPath.value = p
          }
          if (data?.Err) tell(data.Err)
          if (data?.Ok) {
            choosePane(paneIndex)
            void receiveObjects(target, p, 'drop', data.Ok, stage(target))
          }
        },
      ),
    )
  } catch (e) {
    tell(e)
  }
})
onBeforeUnmount(() => {
  window.removeEventListener('pagehide', flushTransfers)
  flushTransfers()
  cancelReconnect()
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
    :inert="autoLogin"
    :class="{ compact, folded, android, 'nav-open': mobileNav, 'custom-frame': customFrame }"
    aria-label="EaseShell"
    @pointerdown.capture="leavePath"
    @focusin="leavePath"
    @dragover.prevent
    @drop.prevent="dropPath = ''"
  >
    <PhoneFrame
      v-if="android"
      ref="phoneFrame"
      :generation="current ? generations.get(current.h.id) : undefined"
      v-model:page="phonePage"
      v-model:query="sidebarQuery"
      @retry-settings="retrySettings"
      :hosts="hosts"
      :tabs="tabs"
      :current="current"
      :active="active"
      :offline="offline"
      :jobs="queue.length"
      :quick="!!quickHost"
      :share="sharePending"
      :busy="busy"
      @command="phoneCommand"
      @choose="chooseSession"
      @close="closeSession"
      @terminal="current && termRequest(current, $event)"
      @sheet="frameSheet = $event"
      @dismiss="documents(true)"
    >
      <template #transfers>
        <PhoneTransfers
          :jobs="jobs"
          @control="controlJob"
          @locate="locate"
          @remove="removeJob"
          @copy="copyError"
        />
      </template>
    </PhoneFrame>
    <header v-if="!android" class="ks-titlebar">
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
              <ContextMenuRoot v-for="{ id, h, pinned, attention, title, pending: held } in tabs" :key="id">
                <ContextMenuTrigger as-child>
                  <div
                    class="ks-tab"
                    :class="{ chosen: id === active, paired: id === splitTerm?.id || id === twin?.id }"
                    :title="
                      (h.production ? tr('生产主机 · ') : '') +
                      (title ? title + ' · ' : '') +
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
                      <Pin v-if="pinned" class="tab-pin" />
                      <small v-if="held" class="tab-temp">{{ tr('等待连接') }}</small>
                      <span>{{ tabLabel(id, h) }}</span>
                      <b v-if="h.production" class="production">PROD</b>
                      <i v-if="temporary(h)" class="tab-temp">{{ tr('临时') }}</i>
                      <i v-if="attention" class="ks-live"></i>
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
                </ContextMenuTrigger>
                <ContextMenuPortal>
                  <ContextMenuContent class="ks-pop" :collision-padding="10">
                    <ContextMenuItem @select="renameTab(id, h)"
                      ><Pencil />{{ tr('重命名标签') }}</ContextMenuItem
                    >
                    <ContextMenuItem @select="open(h, false, true)"
                      ><Plus />{{ tr('新建终端') }}</ContextMenuItem
                    >
                    <ContextMenuItem v-if="!temporary(h)" @select="newWindow(h)"
                      ><CopyPlus />{{ tr('在新窗口连接') }}</ContextMenuItem
                    >
                    <ContextMenuItem v-if="generations.has(h.id)" @select="viewStatus(h)"
                      ><Activity />{{ tr('主机状态') }}</ContextMenuItem
                    >
                    <ContextMenuItem @select="togglePin(id)"
                      ><component :is="pinned ? PinOff : Pin" />{{
                        pinned ? tr('取消固定标签') : tr('固定标签')
                      }}</ContextMenuItem
                    >
                    <ContextMenuItem v-if="title" @select="resetTitle(id)"
                      ><RefreshCw />{{ tr('恢复默认名称') }}</ContextMenuItem
                    >
                    <ContextMenuItem v-if="temporary(h)" @select="saveTemporary(h)"
                      ><Plus />{{ tr('保存为主机…') }}</ContextMenuItem
                    >
                    <ContextMenuItem
                      :disabled="!tabs.some((t) => t.id !== id && !t.pinned && !hasJob(t.h))"
                      @select="closeOthers(id)"
                      ><X />{{ tr('关闭其他标签') }}</ContextMenuItem
                    >
                    <ContextMenuItem @select="closeTabs(h, id)"><X />{{ tr('关闭标签') }}</ContextMenuItem>
                  </ContextMenuContent>
                </ContextMenuPortal>
              </ContextMenuRoot>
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
                <component :is="id[0] === 'f' ? FolderOpen : Terminal" />{{ tabLabel(id, h) }}
              </DropdownMenuItem>
            </DropdownMenuContent></DropdownMenuPortal
          >
        </DropdownMenuRoot>
        <button class="ico" :aria-label="tr('新建窗口')" :title="tr('新建窗口')" @click="newWindow()">
          <CopyPlus />
        </button>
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
          :title="tr('命令面板') + (mac ? '  ⌘⇧P' : '  Ctrl+Shift+P')"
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
      v-if="mobileNav && !android"
      :aria-label="tr('收起主机')"
      class="ks-backdrop"
      @click="mobileNav = false"
    ></button>
    <aside v-if="!android" class="ks-nav">
      <label class="ks-lookup"
        ><Search /><input
          v-model="sidebarQuery"
          ref="sidebarSearch"
          @keydown="searchKeys"
          :placeholder="tr('搜索主机')"
          :title="tr('支持 user@host:端口 或 ssh -p 端口 user@host')"
          autocomplete="off"
          spellcheck="false"
          :aria-activedescendant="searchResult ? 'match-' + searchResult.id : undefined"
          aria-controls="host-results"
          :aria-label="tr('搜索主机')" /><kbd v-if="!sidebarQuery">{{ mac ? '⌘ K' : 'Ctrl K' }}</kbd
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
      <ContextMenuRoot
        ><ContextMenuTrigger as-child>
          <div class="ks-hosts" id="host-results" @contextmenu.capture="groupTarget">
            <template v-for="g in groups" :key="g">
              <CollapsibleRoot
                v-if="matches(g).length || (g && !sidebarQuery)"
                :open="!!sidebarQuery || groupOpen[g]"
                @update:open="groupOpen[g] = $event"
              >
                <div class="group-row" :data-host-group="g">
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
                <CollapsibleContent @contextmenu.stop>
                  <ContextMenuRoot v-for="h in matches(g)" :key="h.id">
                    <ContextMenuTrigger as-child>
                      <div
                        class="ks-server"
                        :class="{
                          current: searchResult ? searchResult.id === h.id : focusedHost === h.id,
                          searching: !!searchResult,
                        }"
                      >
                        <button
                          class="ks-name"
                          :id="'match-' + h.id"
                          :title="
                            tr(behavior.openFiles ? '{0} · 双击打开文件' : '{0} · 双击打开终端', h.address)
                          "
                          @click="highlightHost(h)"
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
                          /><span
                            >{{ h.name
                            }}<small v-if="searchResult && h.name !== endpoint(h)">{{
                              endpoint(h)
                            }}</small></span
                          ><small v-if="h.production" class="production">{{ tr('生产') }}</small>
                          <i
                            v-if="connected(h) && !offline.has(h.id)"
                            class="ks-live"
                            :aria-label="tr('已连接')"
                          ></i>
                        </button>
                        <button
                          class="ico ks-browse"
                          :aria-label="tr(behavior.openFiles ? '打开 {0} 终端' : '打开 {0} 文件', h.name)"
                          :title="tr(behavior.openFiles ? '打开终端' : '打开文件')"
                          @click="open(h, !behavior.openFiles)"
                        >
                          <component :is="behavior.openFiles ? Terminal : FolderOpen" />
                        </button>
                      </div>
                    </ContextMenuTrigger>
                    <ContextMenuPortal
                      ><ContextMenuContent class="ks-pop" :collision-padding="10">
                        <ContextMenuItem @select="open(h, false)"
                          ><Terminal />{{ tr('打开终端') }}</ContextMenuItem
                        >
                        <ContextMenuItem @select="open(h, true)"
                          ><FolderOpen />{{ tr('打开文件') }}</ContextMenuItem
                        >
                        <ContextMenuItem v-if="connected(h)" @select="open(h, false, true)"
                          ><Plus />{{ tr('新建终端') }}</ContextMenuItem
                        >
                        <ContextMenuItem @select="newWindow(h)"
                          ><CopyPlus />{{ tr('在新窗口连接') }}</ContextMenuItem
                        >
                        <ContextMenuItem v-if="generations.has(h.id)" @select="manageTunnel(h)">
                          <ArrowRightLeft />{{ tr('本地端口转发') }}
                        </ContextMenuItem>
                        <template v-else>
                          <ContextMenuItem
                            v-for="via in hosts.filter(
                              (item) => item.id !== h.id && generations.has(item.id),
                            )"
                            :key="via.id"
                            @select="connectVia(h, via.id)"
                          >
                            <Link2 />{{ tr('通过 {0} 连接', via.name) }}
                          </ContextMenuItem>
                          <ContextMenuItem v-if="viaHosts.has(h.id)" @select="connectVia(h)">
                            {{ tr('直接连接') }}
                          </ContextMenuItem>
                        </template>
                        <ContextMenuItem v-if="generations.has(h.id)" @select="viewStatus(h)"
                          ><Activity />{{ tr('主机状态') }}</ContextMenuItem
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
                        <ContextMenuItem @select="copySsh(h)"
                          ><Copy />{{ tr('复制 SSH 命令') }}</ContextMenuItem
                        >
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
            <button v-if="quickHost" class="quick-host" @click="quickConnect">
              <Plus />{{ tr('仅连接这一次') }}
            </button>
            <p v-if="sidebarQuery.trim() && !searchResult && !quickHost" class="ks-empty">
              {{ tr('未找到主机') }}
            </p>
            <div v-if="searchResult" class="ks-hints">
              {{ tr(behavior.openFiles ? 'Enter 文件　Shift+Enter 终端' : 'Enter 终端　Shift+Enter 文件') }}
            </div>
          </div> </ContextMenuTrigger
        ><ContextMenuPortal
          ><ContextMenuContent class="ks-pop" :collision-padding="10">
            <ContextMenuItem @select="addToGroup"><Plus />{{ tr('添加主机') }}</ContextMenuItem>
            <ContextMenuItem @select="importToGroup"><FileUp />{{ tr('导入 SSH 配置') }}</ContextMenuItem>
            <ContextMenuItem @select="group()"><FolderPlus />{{ tr('新建分组') }}</ContextMenuItem>
            <ContextMenuItem v-if="menuGroup" @select="group(menuGroup)"
              ><Pencil />{{ tr('重命名') }}</ContextMenuItem
            >
            <ContextMenuItem v-if="menuGroup" @select="group(menuGroup, true)">{{
              tr('删除分组')
            }}</ContextMenuItem>
            <ContextMenuItem @select="refreshHosts"><RefreshCw />{{ tr('刷新主机列表') }}</ContextMenuItem>
          </ContextMenuContent></ContextMenuPortal
        ></ContextMenuRoot
      >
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
            :dark="dark"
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
            :aria-label="!dark ? tr('深色模式') : tr('浅色模式')"
            :title="!dark ? tr('深色模式') : tr('浅色模式')"
            @click="mode = !dark ? 'dark' : 'light'"
          >
            <component :is="!dark ? Moon : Sun" />
          </button>
          <DialogRoot v-model:open="settingsOpen">
            <DialogTrigger
              class="ico"
              :aria-label="tr('设置')"
              :title="
                nextRelease
                  ? tr('关于与更新') + ' · v' + nextRelease
                  : tr('设置') + (mac ? '  ⌘,' : '  Ctrl+,')
              "
              style="position: relative"
              ><Settings /><span
                v-if="nextRelease"
                aria-hidden="true"
                style="
                  position: absolute;
                  top: 1px;
                  right: 1px;
                  width: 7px;
                  height: 7px;
                  border-radius: 50%;
                  background: var(--accent);
                "
            /></DialogTrigger>
            <DialogPortal>
              <DialogContent
                class="preferences"
                :aria-describedby="undefined"
                @close-auto-focus="!!active && (!isFiles || !!splitTerm) && $event.preventDefault()"
                @escape-key-down="settingsPage?.back() && $event.preventDefault()"
                @interact-outside.prevent
              >
                <DialogTitle class="pref-sr">{{ tr('设置') }}</DialogTitle>
                <Preferences
                  ref="settingsPage"
                  :frame="customFrame"
                  :export-files="caps.pasteRemoteIntoOs"
                  :notice="toast"
                  @retry="retrySettings"
                  @close="settingsOpen = false"
                  @notice="tell"
                  @notifications="optIn"
                />
              </DialogContent>
            </DialogPortal>
          </DialogRoot>
        </div>
      </div>
    </aside>

    <main
      v-show="!android || phonePage === 'work'"
      class="ks-main"
      style="position: relative"
      :class="{ divided, dual }"
      :style="{ '--ratio': ratio + '%' }"
    >
      <div v-if="!android && !tabs.length" class="start">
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
            <button
              @click="open(h)"
              :title="tr(behavior.openFiles ? '打开 {0} 文件' : '打开 {0} 终端', h.name)"
            >
              <component :is="h.pinned ? Pin : Server" /><strong>{{ h.name }}</strong
              ><small>{{ h.user }}@{{ h.address }}</small></button
            ><button v-if="behavior.openFiles" :title="tr('打开终端')" @click="open(h, false)">
              <Terminal />{{ tr('终端') }}</button
            ><button v-else :title="tr('打开文件')" @click="open(h, true)">
              <FolderOpen />{{ tr('文件') }}
            </button>
          </div>
          <button v-if="lastWorkspace" class="launch-action" @click="continueWorkspace">
            <RotateCcw />{{ tr('继续上次工作') }}
          </button>
          <button v-if="workspaces.length" class="launch-action" @click="showLibrary('workspace')">
            <Columns2 />{{ tr('打开工作区…') }}
          </button>
          <button class="launch-action" @click="focusSearch">
            <Search />{{ tr('搜索全部主机') }}<kbd>{{ mac ? '⌘ K' : 'Ctrl K' }}</kbd>
          </button>
        </div>
      </div>
      <div v-if="current?.pending" class="start">
        <div class="launcher held">
          <h2>{{ current.title || current.h.name }}</h2>
          <p>{{ endpoint(current.h) }} · {{ current.pending.row.files ? 'SFTP' : 'SSH' }}</p>
          <p v-if="current.pending.row.path">
            {{ current.pending.row.path }}
            {{ current.pending.row.right ? ' ↔ ' + current.pending.row.right : '' }}
          </p>
          <button
            v-if="findSaved(current.pending.row.host)"
            class="ks-btn main"
            :disabled="busy"
            @click="connectSaved(current)"
          >
            {{ tr('连接并恢复') }}
          </button>
          <small v-else>{{ tr('主机已更改或删除') }}</small>
        </div>
      </div>
      <div
        v-for="t in tabs.filter((x) => x.id[0] === 't')"
        v-show="visibleTerm(t)"
        :key="t.id"
        class="ks-view ks-terminal-pane"
        :data-terminal="t.id"
        :class="{ 'twin-right': !!twin && t.rightTerm, 'twin-focused': !!twin && active === t.id }"
        @focusin="focusPane(t)"
        @pointerdown.capture="focusPane(t)"
      >
        <div v-if="dropTerminal === t.id" class="ks-drop">
          {{ tr('上传到') }} {{ t.h.user }}@{{ t.h.name }} · {{ t.transferDir || tr('选择远程目录') }}
        </div>
        <TerminalPane
          :ref="(el) => terminalRef(t, el)"
          :native-exchange="caps.pasteLocalFiles"
          :android="android"
          :command-alert="t.alert"
          @request="(type, value) => termRequest(t, type, value)"
          @integration="termIntegration(t, $event)"
          :tab="t.id"
          :id="t.h.id"
          :visible="visibleTerm(t)"
          :name="t.h.name"
          :dark="dark"
          :scheme-id="visibleTerm(t) && previewTheme ? previewTheme : terminalTheme"
          :passive="twin === t"
          :blocked="
            frameSheet ||
            fileSheet ||
            !!dock ||
            !!termDownload ||
            palette ||
            importing ||
            !!editor ||
            settingsOpen ||
            !!modal ||
            previewTheme !== null
          "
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
              :dark="dark"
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
        <div class="ks-status" v-if="!android || t.ended">
          <div v-if="!android && t.id === active && !t.ended" id="monitor-slot" />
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
          <button v-if="reconnecting === t.id && t.id === active" @click="cancelReconnect">
            {{ tr('取消自动重连') }}
          </button>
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
      <PhoneFiles
        v-if="android && isFiles && !current?.pending"
        ref="phoneFiles"
        :key="active"
        v-model:selected="host.selected"
        v-model:filter="host.filter"
        :rows="rows"
        :path="host.path"
        :request="host.request"
        :loading="host.loading"
        :error="host.error"
        :busy="busy"
        :share="sharePending"
        :highlight="host.highlight"
        :hidden="host.hidden"
        :temporary="temporary(host)"
        :places="optionsFor(host)"
        @sheet="fileSheet = $event"
        @nav="nav"
        @action="phoneFileAction"
        @dismiss="documents(true)"
      />
      <div
        v-for="(
          { view: host, segments, rows, counts, selected, selectedNames, chosen, selectionLabel, sort, asc },
          i
        ) in android ? [] : panels"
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
            <DropdownMenuRoot>
              <DropdownMenuTrigger class="ico" :aria-label="tr('收藏夹')" :title="tr('收藏夹')"
                ><Star
              /></DropdownMenuTrigger>
              <DropdownMenuPortal>
                <DropdownMenuContent
                  class="ks-pop places-pop"
                  align="end"
                  :side-offset="6"
                  :collision-padding="8"
                >
                  <DropdownMenuItem
                    v-if="!temporary(host)"
                    :disabled="!host.path || !!host.error"
                    @select="savePlace(host.path)"
                    ><Star />{{ tr('收藏当前目录') }}</DropdownMenuItem
                  >
                  <DropdownMenuItem
                    v-if="dual && !temporary(host)"
                    :disabled="!fileTab?.right?.path || !!fileTab?.right?.error || !!fileTab?.h.error"
                    @select="savePlace(fileTab!.h.path, true)"
                    ><Columns2 />{{ tr('保存这组双栏') }}</DropdownMenuItem
                  >
                  <DropdownMenuItem
                    v-for="item of places"
                    :key="item.id"
                    :title="itemSummary(item)"
                    @select="goPlace(item)"
                    ><Folder />{{ item.name }}</DropdownMenuItem
                  >
                  <template v-if="recent.get(host.id)?.length">
                    <small>{{ tr('最近访问') }}</small>
                    <DropdownMenuItem v-for="p in recent.get(host.id)" :key="p" :title="p" @select="nav(p)"
                      ><FolderOpen /><span>{{ p }}</span></DropdownMenuItem
                    >
                    <DropdownMenuItem @select="recent.delete(host.id)">{{
                      tr('清空最近访问')
                    }}</DropdownMenuItem>
                  </template>
                  <DropdownMenuItem @select="showLibrary()"
                    ><Ellipsis />{{ tr('管理收藏和片段') }}</DropdownMenuItem
                  >
                </DropdownMenuContent>
              </DropdownMenuPortal>
            </DropdownMenuRoot>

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
              :title="tr('转到远程路径') + (mac ? '  ⌘L' : '  Ctrl+L')"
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
                :aria-label="tr('双栏同步浏览')"
                :title="tr('双栏同步浏览')"
                :aria-pressed="!!linkedFolders"
                :disabled="busy || !host.path || !other?.path"
                @click="toggleLinkedFolders"
              >
                <Link2 />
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
              :disabled="
                !selected.length || (android && (selected.length !== 1 || !selectedEntries(host)[0]?.regular))
              "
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
            @input="changeQuery(host)"
            :placeholder="tr('在当前目录中搜索')"
            @keydown="queryKeys"
            @keydown.esc="toggleSearch"
          /><button class="ico" :aria-label="tr('关闭搜索')" @click="toggleSearch"><X /></button>
        </div>
        <div v-if="difference" class="diff-bar" :title="tr('按名称、大小和时间比较，未检查内容')">
          <span>{{ difference.size ? countLabel('项', difference.size) : tr('未发现元数据差异') }}</span>
          <label><input type="checkbox" v-model="diffOnly" />{{ tr('仅显示差异') }}</label>
          <button class="ico" :aria-label="tr('退出比较')" @click="comparison = undefined"><X /></button>
        </div>
        <div class="ks-columnarea" :class="{ rawBytes: behavior.exactSize, utc: behavior.utc }">
          <FileMenu
            :items="chosen"
            :locked="busy || host.loading || !!host.error"
            :hidden="host.hidden"
            :dual="dual"
            :caps="caps"
            :temporary="temporary(host)"
            @select="menuSelect"
            @close="menuClose"
          >
            <div
              class="ks-list"
              tabindex="-1"
              :ref="(el) => mountedList(host, el)"
              @scroll="host.scroll = ($event.target as HTMLElement).scrollTop"
              @contextmenu.capture="context"
              @keydown="fileKeys"
              @click.self="resetFileSelection(host)"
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
              <FileWindow :items="rows" @ready="bindWindow(host, $event)" v-slot="{ visible }">
                <button
                  class="ks-entry ks-grid"
                  v-for="entry of visible"
                  :key="entry.name"
                  :data-file="entry.name"
                  :title="
                    caps.dragRemoteToOs
                      ? caps.pasteRemoteIntoOs && entry.regular
                        ? tr('拖到桌面或文件夹空白处下载 · Alt 拖动使用系统复制')
                        : tr('拖到桌面或资源管理器文件夹空白处下载')
                      : undefined
                  "
                  @pointerdown="startOutbound($event, entry)"
                  @pointermove="moveOutbound"
                  @pointerup="finishOutbound"
                  @pointercancel="stopOutbound"
                  @lostpointercapture="stopOutbound"
                  @dragstart.prevent
                  :aria-pressed="selectedNames.has(entry.name)"
                  :class="{
                    delivered: host.highlight === entry.name,
                    dropinto: i === dropPane && dropPath === join(host.path, entry.name),
                  }"
                  @click="pick(entry, $event)"
                  @dblclick="!android && openEntry(entry)"
                >
                  <span class="ks-filename"
                    ><component
                      :is="fileIcon(entry)"
                      :class="entry.dir ? 'ks-dir' : 'ks-ext-' + entry.name.split('.').pop()"
                    /><span>{{ entry.name }}</span
                    ><small v-if="difference?.has(entry.name)" class="diff-name">{{
                      message(difference.get(entry.name))
                    }}</small></span
                  >
                  <span :title="behavior.exactSize && !entry.dir ? displaySize(entry.size) : undefined">{{
                    displaySize(entry.dir ? null : entry.size)
                  }}</span><span>{{ displayTime(entry) }}</span
                  ><span>{{ entry.mode }}</span>
                </button>
              </FileWindow>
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
          </FileMenu>
          <div v-if="dropPath && dropPane === i" class="ks-drop">
            {{ dragCount ? tr('上传 {0} 到', countLabel('项', dragCount)) : tr('上传到') }} {{ host.user }}@{{
              host.name
            }}
            ·
            {{ dropPath }}
          </div>
        </div>
        <div class="ks-status">
          <div v-if="i === side" id="monitor-slot" />
          <span class="ks-user"
            ><i v-if="!host.error" class="ks-live"></i>{{ host.error ? tr('文件连接异常') : 'SFTP' }} ·
            {{ host.user }}@{{ host.name }}</span
          >
          <button v-if="queue.length" class="ks-joblink" @click="action('queue')">
            {{ queue[0].host }} · {{ message(queue[0].state) }} {{ queue[0].progress }}%
          </button>
          <div v-if="selected.length" class="m4-selection">
            <span>{{ selectionLabel }}</span>
            <button :aria-label="tr('复制路径')" :title="tr('复制路径')" @click="action('copy')">
              <Copy /><span>{{ tr('复制路径') }}</span></button
            ><button :aria-label="tr('取消选择')" :title="tr('取消选择')" @click="resetFileSelection(host)">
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
      <UploadDock
        v-if="dock"
        :model="dock"
        :busy="busy"
        @cancel="cancelDock"
        @confirm="confirmDock"
        @text="pasteInstead"
      />
    </main>
    <div
      v-if="sharePending && phonePage === 'work' && !isFiles && !modal && !editor && !dock"
      role="status"
      class="ks-toast transfer-result"
    >
      <span>{{ tr('有文件待上传，请打开目标主机的文件页') }}</span>
      <button v-if="current?.ready" @click="switchView(current.h, true)">{{ tr('打开文件') }}</button>
      <button class="ico" :aria-label="tr('忽略')" @click="documents(true)"><X /></button>
    </div>
    <div v-else-if="dragging" role="status" class="ks-toast">
      {{ tr('拖到桌面或文件夹下载 {0}，按 Esc 取消', countLabel('项', dragging)) }}
    </div>
    <div v-else-if="toast && doneJob && !dock && !modal" class="ks-toast transfer-result" role="status">
      <span>{{ message(toast) }}</span>
      <template v-if="doneJob.state === '已完成'">
        <button v-if="doneJob.upload || !android" @click="doneJob.upload ? locate(doneJob) : reveal(doneJob)">
          {{ tr('查看文件') }}
        </button>
        <button v-if="doneJob.upload" @click="copyPath(join(doneJob.path, doneJob.actual!))">
          {{ tr('复制远程路径') }}
        </button>
        <button v-else-if="caps.copyDownloadedFiles" @click="copyLocal(doneJob)">
          {{ tr('复制本地文件') }}
        </button>
      </template>
      <button v-if="pending(doneJob)" @click="controlJob(doneJob, 'cancel')">{{ tr('取消传输') }}</button>
      <button class="ico" :aria-label="tr('关闭')" @click="toast = ''"><X /></button>
    </div>
    <div v-else-if="toast && !dock && !modal" class="ks-toast" role="status">{{ message(toast) }}</div>
    <HostStatus
      v-if="!android && current && !current.pending && !current.ended && generations.has(current.h.id)"
      ref="statusRef"
      @alert="cpuAlert(current.h)"
      :key="[generations.get(current.h.id), active, side, dual].join(':')"
      :id="current.h.id"
      :name="current.h.name"
      :generation="generations.get(current.h.id)!"
      :interval="behavior.monitorInterval"
    />
    <ImportHosts
      v-if="importing"
      :initial-group="importGroup"
      :groups="groups"
      :hosts="hosts"
      @close="importing = false"
      @imported="imported"
    />
    <RemotePicker
      v-if="termDownload"
      :host="termDownload.tab.h"
      :cwd="termDownload.deep ? termDownload.view?.path : termDownload.tab.transferDir"
      :options="optionsFor(termDownload.tab.h)"
      :path="termDownload.path"
      :deep="termDownload.deep"
      :locate="termDownload.locate"
      :locked="busy"
      @pick="downloadPick"
      @close="closePicker"
    />
    <SyncDialog
      v-if="!android && syncStart"
      :request="syncStart"
      :hosts="syncHosts"
      @visible="syncVisible = $event"
      @close="syncStart = undefined"
      @refresh="reloadSync"
    />
    <RemoteEditor
      v-if="editor"
      :id="editor.view.id"
      :host="editor.view.name"
      :path="editor.path"
      :draft-scope="draftIdentities.get(editor.view.id)"
      @close="editor = undefined"
      @refresh="refreshEditorDirectory"
    />
    <div v-if="showProgress" class="ks-toast" role="status">{{ tr('正在连接…') }}</div>
    <DialogRoot :open="!!modal && !autoLogin" @update:open="!$event && closeModal()">
      <DialogPortal>
        <DialogOverlay class="ks-overlay" />
        <DialogContent
          class="ks-modal"
          :class="{ 'm4-transfer': flow || modal === 'queue', 'profile-dialog': modal === 'host' }"
          @open-auto-focus="focusForm"
          @close-auto-focus="afterModal"
          @interact-outside="($event.target as Element).closest('.ks-titlebar') && $event.preventDefault()"
        >
          <div class="ks-modal-head">
            <DialogTitle>{{
              modal === 'record' && record
                ? tr(recordTitles[record.data.kind])
                : modal === 'library' && libraryType === 'workspace'
                  ? tr('打开工作区')
                  : change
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
              <template v-if="modal === 'tunnel'">
                <p>{{ draft.name }}</p>
                <p v-if="tunnelPort">127.0.0.1:{{ tunnelPort }}</p>
                <template v-else>
                  <label class="ks-field"
                    >{{ tr('目标地址') }}<input required v-model.trim="forward.host"
                  /></label>
                  <label class="ks-field"
                    >{{ tr('目标端口')
                    }}<input type="number" min="1" max="65535" required v-model.number="forward.port"
                  /></label>
                  <label class="ks-field"
                    >{{ tr('本地端口（0 自动分配）')
                    }}<input type="number" min="0" max="65535" required v-model.number="forward.local"
                  /></label>
                </template>
              </template>
              <template v-else-if="modal === 'profileTransfer'">
                <button type="button" class="ks-btn" @click="copyProfiles">
                  <Copy />{{ tr('导出主机配置') }}
                </button>
                <small v-if="profilesCopied" role="status">{{ tr('已复制主机配置') }}</small>
                <label class="ks-field">
                  {{ tr('粘贴要导入的主机配置') }}
                  <textarea v-model="profileText" rows="6" maxlength="250000" spellcheck="false" />
                </label>
                <p v-if="profilePreview">
                  {{ tr('可导入 {0} 台主机', profilePreview.candidates.length) }} ·
                  {{ tr('跳过 {0} 个同名主机', profilePreview.skipped) }}
                </p>
                <p v-else-if="profileText">{{ tr('配置格式无效') }}</p>
              </template>
              <template v-else-if="modal === 'record' && record">
                <label class="ks-field"
                  >{{ tr('名称')
                  }}<input
                    v-model="newName"
                    maxlength="100"
                    required
                    @focus="($event.target as HTMLInputElement).select()"
                /></label>
                <label v-if="record.data.kind === 'snippet'" class="ks-field"
                  >{{ tr('命令内容')
                  }}<textarea
                    v-model="recordBody"
                    :placeholder="tr('支持 {{name}} 参数，请勿保存密码')"
                    rows="5"
                    spellcheck="false"
                    required
                    maxlength="16384"
                  ></textarea>
                </label>
                <p v-if="record.data.kind === 'workspace' && tabs.some((t) => temporary(t.h))">
                  {{ tr('工作区将恢复已保存的主机') }}
                </p>
                <p v-if="record.data.kind !== 'snippet'">{{ itemSummary(record) }}</p>
              </template>
              <template v-else-if="modal === 'library'">
                <div class="saved-tools">
                  <button type="button" class="ks-btn" @click="newSnippet">
                    <Plus />{{ tr('新建命令片段') }}
                  </button>
                  <button type="button" class="ks-btn" :disabled="!canStore" @click="saveWorkspace">
                    <Plus />{{ tr('保存工作区') }}
                  </button>
                </div>
                <p v-if="!libraryList.length">{{ tr('无保存内容') }}</p>
                <div v-for="item in libraryList" :key="item.id" class="saved-row">
                  <button type="button" :title="itemSummary(item)" @click="activateRecord(item)">
                    <component
                      :is="
                        item.data.kind === 'workspace'
                          ? Columns2
                          : item.data.kind === 'place'
                            ? Folder
                            : Terminal
                      "
                    /><span
                      >{{ item.name }}<small>{{ itemSummary(item) }}</small></span
                    >
                  </button>
                  <button
                    type="button"
                    class="ico"
                    :title="tr('重命名')"
                    :aria-label="tr('重命名')"
                    @click="editRecord(item)"
                  >
                    <Pencil />
                  </button>
                  <button
                    type="button"
                    class="ico"
                    :title="tr('移除')"
                    :aria-label="tr('移除')"
                    @click="removeRecord(item)"
                  >
                    <Trash2 />
                  </button>
                </div>
              </template>
              <template v-else-if="modal === 'restore' && record?.data.kind === 'workspace'">
                <b>{{ record.name }}</b>
                <div v-for="(t, i) in record.data.tabs" :key="i" class="saved-row">
                  <component :is="t.files ? Folder : Terminal" /><span
                    >{{ t.title || findSaved(t.host)?.name || endpoint(t.host)
                    }}<small
                      >{{ endpoint(t.host) }} {{ t.path }} {{ t.right ? ' ↔ ' + t.right : '' }}</small
                    ></span
                  >
                  <small v-if="!findSaved(t.host)">{{ tr('主机已更改或删除') }}</small>
                </div>
              </template>
              <p v-else-if="modal === 'removeRecord'">{{ record?.name }}</p>
              <template v-else-if="modal === 'insert'">
                <label v-for="key of snippetNames(recordBody)" :key="key" class="ks-field"
                  >{{ key }}
                  <input v-model="params[key]" required autocomplete="off" maxlength="2048" />
                </label>
                <label class="ks-field" v-if="insertTo"
                  >{{ tr('Shell 类型') }} · {{ endpoint(insertTo.h) }}
                  <select v-model="useShell">
                    <option value="copy">{{ tr('仅复制') }}</option>
                    <option value="posix">POSIX · sh / bash / zsh</option>
                  </select>
                </label>
                <pre class="snippet-preview">{{ commandPreview }}</pre>
              </template>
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
                  <p>{{ tr('保留已有文件') }}</p>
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
              <label v-else-if="modal === 'renameTab'" class="ks-field"
                >{{ tr('标签名称')
                }}<input
                  v-model.trim="newName"
                  maxlength="100"
                  required
                  @focus="($event.target as HTMLInputElement).select()"
              /></label>
              <HostForm
                v-else-if="modal === 'host' || modal === 'temporary'"
                :android="android"
                :temporary="modal === 'temporary'"
                v-model="draft"
                v-model:secret="secret"
                v-model:remember="remember"
                :vault="vault && modal !== 'temporary'"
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
                    <template v-if="vault && !temporary(draft)">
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
                ><div class="ks-destination">
                  {{ selected.length ? join(host.path, selected[0]) : host.path }}
                </div>
                <p v-if="!selected.length">
                  {{ endpoint(host) }} · {{ fileSummary(fileStats(host.entries)) }}
                </p>
                <p v-for="e in rows.filter((e) => selected.includes(e.name))" :key="e.name">
                  {{ e.mode }} · {{ displaySize(e.dir ? null : e.size) }} · {{ displayTime(e) }}
                </p></template
              >
              <p v-if="modal === 'toPath'" dir="ltr">{{ promptPath }}</p>
              <template v-if="flow">
                <p v-if="flow.cut">{{ tr('仅复制，保留本地原件') }}</p>
                <p v-if="flow.copyStamp != null">{{ tr('下载完成后复制到系统剪贴板') }}</p>
                <p v-if="flow.rejected?.length" class="delete-warning">
                  {{ tr('已排除 {0} 项', flow.rejected.length) }} · {{ flow.rejected.join('、') }}
                </p>
                <div class="ks-destination">
                  <b
                    >{{ flow.h.production ? tr('生产主机 · ') : ''
                    }}{{ flow.up ? tr('上传到') : tr('下载自') }}</b
                  >
                  {{ flow.h.user }}@{{ flow.h.name }} · {{ flow.p }}
                </div>
                <p v-if="flow.destination">{{ tr('本机 ·') }} {{ flow.destination }}</p>
                <div v-if="flow.up && generations.has(flow.h.id)" class="capacity-line">
                  <button type="button" class="ks-link" :disabled="checkingSpace" @click="checkSpace">
                    {{ checkingSpace ? '…' : tr('检查可用空间') }}
                  </button>
                  <span v-if="capacity === null">{{ tr('服务器未提供容量') }}</span>
                  <span v-else-if="capacity != null" :class="{ low: capacity < plannedStats.bytes }"
                    >{{ capacity < plannedStats.bytes ? tr('可用空间不足') : tr('可用空间') }} ·
                    {{ format(capacity) }}</span
                  >
                </div>
                <div class="m4-summary">
                  <b aria-live="polite">{{ fileSummary(plannedStats) }}</b>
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
                <small>{{ tr('保留已有文件和已完成的传输。') }}</small>
              </template>
              <div v-if="modal === 'queue'" class="ks-jobs">
                <button type="button" v-if="!android" @click="syncTasks">
                  <FolderSync />{{ tr('同步文件夹…') }}
                </button>
                <label class="parallel"
                  >{{ tr('并行主机数')
                  }}<select v-model.number="parallel">
                    <option v-for="n in 3" :key="n" :value="n">{{ n }}</option>
                  </select></label
                >
                <div class="batch-actions">
                  <label
                    ><input type="checkbox" :checked="behavior.notifications" @change="optIn" />{{
                      tr('系统通知')
                    }}</label
                  >
                </div>
                <div v-if="!jobs.length && !transferRecords.length" class="ks-empty">
                  <Inbox />{{ tr('暂无传输任务') }}
                </div>
                <section v-for="batch in transferRecords" :key="batch.key" class="ks-job">
                  <div class="m4-summary">
                    <b>{{ tr('其他窗口的传输记录') }} · {{ new Date(batch.updated).toLocaleString() }}</b>
                    <button type="button" class="ks-link" @click="forgetTransferRecord(batch.key)">
                      {{ tr('移除记录') }}
                    </button>
                  </div>
                  <div v-for="(receipt, index) in batch.receipts" :key="index">
                    {{ receipt.host }} · {{ receipt.upload ? '↑' : '↓' }} {{ receipt.names.join(', ') }} ·
                    {{ receipt.path }} · {{ receipt.progress }}%
                  </div>
                  <small>{{ tr('核对目标后重新传输') }}</small>
                </section>
                <div class="m4-summary" v-if="jobs.length">
                  <b>{{ countLabel('项', jobs.length) }}　{{ summary }}</b>
                  <button type="button" class="ks-link" v-if="failed.length" @click="retry(failed)">
                    {{ tr('重试失败项') }}
                  </button>
                  <button type="button" class="ks-link" @click="clearDone">{{ tr('清除已结束任务') }}</button>
                </div>
                <ContextMenuRoot v-for="job in [...jobs].reverse()" :key="job.id" :modal="false">
                  <ContextMenuTrigger as-child>
                    <div
                      class="ks-job"
                      :class="{ 'batch-focus': highlightedBatch === job.batch }"
                      tabindex="0"
                    >
                      <div v-if="job.batch && grouped.get(job.batch)?.at(-1) === job" class="batch-actions">
                        <button
                          type="button"
                          v-if="grouped.get(job.batch)?.some(pending)"
                          class="ks-link"
                          @click="batchAlert(job)"
                        >
                          {{ watching.has(job.batch) ? tr('取消本批提醒') : tr('本批完成时提醒我') }}
                        </button>
                        <button
                          type="button"
                          v-if="batchCopies(job)"
                          class="ks-link"
                          @click="copyBatch(fromBatch(jobs, job.batch))"
                        >
                          {{ tr('复制本批成功项') }}
                        </button>
                      </div>
                      <b
                        ><component :is="job.upload ? ArrowUpFromLine : ArrowDownToLine" />{{
                          job.entries.map((x) => x.name).join(language === 'en' ? ', ' : '、')
                        }}</b
                      >
                      <small
                        >{{ job.upload ? tr('上传至') : tr('下载自') }} {{ job.host }} · {{ job.path }}</small
                      ><small v-if="job.destination">{{ tr('保存到') }} {{ job.destination }}</small
                      ><small v-if="pending(job) && job.bytes"
                        >{{ format(job.bytes) }} / {{ format(job.total) }} · {{ format(job.speed) }}/s
                        {{ job.entries[0].dir ? tr('（当前文件）') : '' }}</small
                      ><small v-if="job.actual"
                        >{{ job.actual }} · {{ countLabel('文件', job.count ?? 0) }}</small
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
                        <button
                          type="button"
                          class="ks-link"
                          v-if="job.state === '失败' && !job.image && !android"
                          @click="retry([job])"
                        >
                          {{ tr('从头重试') }}
                        </button>
                        <button
                          v-if="caps.copyDownloadedFiles && job.state === '已完成' && !job.upload"
                          type="button"
                          class="ks-link"
                          @click="copyLocal(job)"
                        >
                          {{ tr('复制到剪贴板') }}
                        </button>
                        <button
                          type="button"
                          class="ks-link"
                          v-if="job.state === '已完成' && !job.upload && !android"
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
                        <button
                          type="button"
                          class="ks-link"
                          v-if="job.state === '已完成' && job.upload && hasTerminal(job)"
                          @click="insertJob(job)"
                        >
                          {{ tr('插入路径…') }}
                        </button>
                      </div>
                    </div>
                  </ContextMenuTrigger>
                  <ContextMenuPortal>
                    <ContextMenuContent class="ks-pop" :collision-padding="10">
                      <template v-if="job.state === '已完成'">
                        <ContextMenuItem v-if="!job.upload && !android" @select="reveal(job)"
                          ><FolderOpen />{{
                            mac
                              ? tr('在 Finder 中显示')
                              : windowsDesktop
                                ? tr('在资源管理器中显示')
                                : tr('在文件管理器中显示')
                          }}</ContextMenuItem
                        >
                        <ContextMenuItem @select="locate(job)"
                          ><Folder />{{ tr('定位远端') }}</ContextMenuItem
                        >
                        <ContextMenuItem
                          v-if="!job.upload && caps.copyDownloadedFiles"
                          @select="copyLocal(job)"
                          ><Files />{{ tr('复制本地文件') }}</ContextMenuItem
                        >
                        <ContextMenuItem
                          @select="copyPath(join(job.path, job.upload ? job.actual! : job.entries[0].name))"
                          ><Copy />{{ tr('复制远程路径') }}</ContextMenuItem
                        >
                        <ContextMenuItem v-if="job.upload && hasTerminal(job)" @select="insertJob(job)"
                          ><Terminal />{{ tr('插入路径…') }}</ContextMenuItem
                        >
                      </template>
                      <ContextMenuItem
                        v-if="job.state === '传输中' || job.state === '排队中'"
                        @select="controlJob(job, 'pause')"
                        >{{ tr('暂停') }}</ContextMenuItem
                      >
                      <ContextMenuItem
                        v-if="job.state === '已暂停' || job.state === '已挂起'"
                        @select="controlJob(job, 'resume')"
                        >{{ tr('继续') }}</ContextMenuItem
                      >
                      <ContextMenuItem v-if="pending(job)" @select="batchAlert(job)">{{
                        watching.has(job.batch!) ? tr('取消本批提醒') : tr('本批完成时提醒我')
                      }}</ContextMenuItem>
                      <ContextMenuItem
                        v-if="pending(job)"
                        :disabled="job.state === '正在取消'"
                        @select="controlJob(job, 'cancel')"
                        ><X />{{ tr('取消传输') }}</ContextMenuItem
                      >
                      <ContextMenuItem
                        v-if="job.state === '失败' && !job.image && !android"
                        @select="retry([job])"
                        ><RefreshCw />{{ tr('从头重试') }}</ContextMenuItem
                      >
                      <ContextMenuItem v-if="job.message" @select="copyError(job)"
                        ><Copy />{{ tr('复制错误信息') }}</ContextMenuItem
                      >
                      <ContextMenuItem v-if="batchCopies(job)" @select="copyBatch(fromBatch(jobs, job.batch))"
                        ><Files />{{ tr('复制本批成功项') }}</ContextMenuItem
                      >
                      <ContextMenuItem v-if="batchFailures(job).length" @select="retry(batchFailures(job))"
                        ><RefreshCw />{{ tr('本批重试失败项') }}</ContextMenuItem
                      >
                      <ContextMenuItem
                        v-if="!pending(job) && job.state !== '已完成' && !job.message"
                        @select="removeJob(job)"
                        >{{ tr('移除') }}</ContextMenuItem
                      >
                    </ContextMenuContent>
                  </ContextMenuPortal>
                </ContextMenuRoot>
              </div>
              <p v-if="problem" role="alert">{{ message(problem) }}</p>
              <footer v-if="!['queue', 'details', 'library'].includes(modal) && (modal !== 'login' || pin)">
                <DialogClose v-if="!android || modal !== 'host'" type="button" class="ks-btn">{{
                  tr('取消')
                }}</DialogClose>
                <button
                  v-if="modal !== 'host' || !secret"
                  :type="modal === 'host' ? 'button' : 'submit'"
                  @click="modal === 'host' && submit(false)"
                  :disabled="
                    (modal === 'login' && !pin) ||
                    (modal === 'profileTransfer' && !profilePreview?.candidates.length)
                  "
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
