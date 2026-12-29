import type { Host, Entry, Choice, Job } from './workspace'
export type Capabilities = {
  platform: string
  pasteLocalFiles: boolean
  dropLocalFiles: boolean
  copyDownloadedFiles: boolean
  copyRemoteWithinSession: boolean
  dragRemoteToOs: boolean
  pasteRemoteIntoOs: boolean
}
export type Formats = { files: boolean; remote: boolean; image: boolean; text: boolean; stamp: number }
export type ClipboardObjects = {
  files: Choice[]
  cut: boolean
  image?: string
  text?: string
  rejected: string[]
  stamp: number
  remote?: { dir: string; items: Entry[] }
}
export type Dock = {
  tab: string
  h: Host
  choices: Choice[]
  path: string
  options: string[]
  image?: string
  text?: string
  stamp?: number
  cut?: boolean
  rejected: string[]
  terminal: boolean
  title: string
  error: string
}
export const none: Capabilities = {
  platform: '',
  pasteLocalFiles: false,
  dropLocalFiles: false,
  copyDownloadedFiles: false,
  copyRemoteWithinSession: false,
  dragRemoteToOs: false,
  pasteRemoteIntoOs: false,
}
// Virtual files are opt-in. Normal Ctrl+C never shares file contents outside this connection.
export function canExport(items: Entry[]) {
  return (
    items.length > 0 &&
    items.length <= 256 &&
    items.every((e) => e.regular && !e.dir && e.size != null && e.name.length < 260) &&
    new Set(items.map((e) => e.name.toLowerCase())).size === items.length
  )
}
export function simpleUpload(files: Choice[], existing: Entry[], production: boolean) {
  return (
    !production &&
    files.length === 1 &&
    !files[0].dir &&
    !files[0].rejected &&
    !!files[0].token &&
    !existing.some((e) => e.name === files[0].name)
  )
}
export function pathText(value: string) {
  let path = value.trim()
  if (path.length > 8192 || /[\x00-\x1f\x7f-\x9f]/.test(path)) return ''
  if ((path.startsWith('"') && path.endsWith('"')) || (path.startsWith("'") && path.endsWith("'")))
    path = path.slice(1, -1)
  if (
    !path ||
    path.startsWith('//') ||
    /^([a-z]+:|[~$])/i.test(path) ||
    path.includes('\\') ||
    path.split('/').includes('..')
  )
    return ''
  return path
}
export function fileText(value: string) {
  const path = pathText(value)
  return path.startsWith('/') ? path : ''
}
export function validImage(name: string) {
  return name.trim() === name && /^[^\\/:*?"<>|\x00-\x1f]{1,220}\.png$/i.test(name)
}
export function compareLists(left: Entry[], right: Entry[]) {
  const a = new Map(left.map((e) => [e.name, e]))
  const b = new Map(right.map((e) => [e.name, e]))
  const diff = new Map<string, string>()
  for (const name of new Set([...a.keys(), ...b.keys()])) {
    const x = a.get(name),
      y = b.get(name)
    if (x?.dir || y?.dir || (x && !x.regular) || (y && !y.regular)) {
      diff.set(name, '未知')
      continue
    }
    if (!x || !y) {
      diff.set(name, x ? '仅左侧' : '仅右侧')
      continue
    }
    if (x.size == null || y.size == null) diff.set(name, '未知')
    else if (x.size !== y.size) diff.set(name, '大小不同')
    else if (x.modified == null || y.modified == null) diff.set(name, '未知')
    else if (x.modified !== y.modified) diff.set(name, '时间不同')
  }
  return diff
}
export const fromBatch = (jobs: Job[], batch?: string) => jobs.filter((j) => j.batch === batch)
export const localCopies = (jobs: Job[]) =>
  jobs.filter((j) => !j.upload && j.state === '已完成').map((j) => j.entries[0].token)
export const temporary = (host: Pick<Host, 'id'>) => host.id.startsWith('temp:')
export function safeError(value: string) {
  return value
    .replace(/(?:[^\s@]+)@(?:[^\s]+)/g, '…')
    .replace(/(?:\b[a-zA-Z]:[\\/]|\\\\|\/)[^\n]*/g, '…')
    .replace(/(?:password|passphrase|token|secret|用户名|账户|口令|密码)\s*[:=]\s*\S+/gi, '…')
    .slice(0, 500)
}
export type SavedHost = Pick<Host, 'id' | 'address' | 'port' | 'user'>
export type SavedTab = {
  host: SavedHost
  files: boolean
  title?: string
  pinned: boolean
  path?: string
  right?: string
  side?: number
  pair?: number
  twin?: number
  rightTerm?: boolean
}
export type SavedItem = {
  id: string
  name: string
  data:
    | { kind: 'place'; host: SavedHost; path: string; right?: string }
    | { kind: 'workspace'; tabs: SavedTab[]; ratio: number; active: number }
    | { kind: 'snippet'; body: string }
}
export function sameProfile(a: SavedHost, b: SavedHost) {
  return a.id === b.id && a.address === b.address && a.port === b.port && a.user === b.user && !temporary(a)
}
export function profile({ id, address, user, port }: Host) {
  return { id, address, user, port }
}
export function quotePath(path: string) {
  return fileText(path) === path ? "'" + path.replaceAll("'", "'\\''") + "'" : ''
}
export function snippetNames(body: string) {
  return Array.from(new Set(Array.from(body.matchAll(/\{\{([a-zA-Z_][a-zA-Z_0-9]{0,39})\}\}/g), (m) => m[1])))
}
export function snippetPreview(body: string, params: Record<string, string>) {
  return body.replace(/\{\{([a-zA-Z_][a-zA-Z_0-9]{0,39})\}\}/g, (original, key) =>
    Object.hasOwn(params, key) ? params[key] : original,
  )
}
