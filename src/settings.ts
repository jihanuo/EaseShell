import { computed, reactive, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { format } from './workspace'

// The application has one window and a single preference store. Settings are
// deliberately device-wide, never part of saved sessions or SSH profiles.
export const defaults = {
  openFiles: false,
  defaultAuth: 'password' as 'password' | 'key' | 'agent',
  connectTimeout: 15,
  keepAlive: 15,
  monitorInterval: 5,
  font: 'auto',
  lineHeight: 114,
  cursor: 'block' as 'block' | 'bar' | 'underline',
  blink: true,
  scrollback: 10000,
  scrollOnInput: true,
  rightPaste: false,
  copySelection: false,
  touchKeys: 'full',
  showHidden: false,
  foldersFirst: true,
  sortBy: 'name' as 'name' | 'size' | 'modified',
  exactSize: false,
  utc: false,
  recentDirs: true,
  confirmUploads: false,
  skipExisting: false,
  notifications: false,
  editorSize: 0,
  wrap: false,
  tabWidth: 4,
  matchCase: true,
}
export type Behavior = typeof defaults
export const behavior = reactive({ ...defaults })
export const mode = ref('dark'),
  terminalTheme = ref('auto'),
  compact = ref(false),
  parallel = ref(2)
const appearance = window.matchMedia('(prefers-color-scheme: dark)')
const prefersDark = ref(appearance.matches)
appearance.addEventListener('change', (event) => {
  prefersDark.value = event.matches
})
export const dark = computed(() => (mode.value === 'system' ? prefersDark.value : mode.value === 'dark'))
export const monospaced = {
  cascadia: 'Cascadia Mono',
  consolas: 'Consolas',
  menlo: 'Menlo',
  jetbrains: 'JetBrains Mono',
  fira: 'Fira Code',
  dejavu: 'DejaVu Sans Mono',
  sf: 'SF Mono',
  ubuntu: 'Ubuntu Mono',
  courier: 'Courier New',
}
export const fontFamily = computed(() => {
  const family = monospaced[behavior.font as keyof typeof monospaced]
  if (family) return '"' + family + '",monospace'
  return behavior.font === 'mono' ? 'monospace' : '"Cascadia Mono",Consolas,Menlo,monospace'
})
export function displaySize(bytes: number | null) {
  return behavior.exactSize && bytes != null ? bytes.toLocaleString('en-US') + ' B' : format(bytes)
}
export function displayTime(item: { modified?: number | null }) {
  if (item.modified == null) return '—'
  const date = new Date(item.modified * 1000)
  return behavior.utc
    ? date.toLocaleString('sv-SE', { timeZone: 'UTC' }).slice(0, 16) + ' UTC'
    : date.toLocaleString('sv-SE').slice(0, 16)
}

export const saveFailures = reactive(new Set<string>())
// An older IPC call must not finish last and silently undo later choices.
// Keep the latest complete snapshot while a previous write is outstanding.
export function preferenceWriter(command: 'preference' | 'save_layout', onError: () => void) {
  let writing = false
  let next: Record<string, unknown> | undefined
  return async function save(snapshot: Record<string, unknown>) {
    next = snapshot
    if (writing) return
    writing = true
    try {
      await Promise.resolve()
      while (next) {
        const current = next
        next = undefined
        try {
          await invoke(command, current)
          saveFailures.delete(command)
        } catch {
          if (!next) {
            saveFailures.add(command)
            onError()
          }
        }
      }
    } finally {
      writing = false
    }
  }
}
