export type Host = {
  id: string
  name: string
  address: string
  user: string
  port: number
  group: string
  auth: 'password' | 'key' | 'agent'
  keyPath?: string | null
  agentId?: string | null
  agentLabel?: string | null
  pinned?: boolean
  lastUsed?: number
  revision: number
  production: boolean
}
export type Entry = {
  name: string
  size: number | null
  dir: boolean
  regular: boolean
  modified: number | null
  mode: string
}
export type Snapshot = {
  hosts: Host[]
  groups: string[]
  theme: string
  terminalTheme: string
  behavior?: Partial<import('./settings').Behavior>
  reading: { language: 'zh-CN' | 'en'; uiSize: number; terminalSize: number }
  layout?: { ratio: number; folded: boolean; parallel: number }
  compact: boolean
  vault: boolean
}
export type Choice = { token: string; name: string; size: number; dir: boolean; rejected?: string }
export type Item = {
  token: string
  name: string
  dir: boolean
  size: number | null
  modified?: number | null
}
export type Existing = Pick<Entry, 'name' | 'size' | 'dir' | 'modified'>
export type Flow = {
  tab?: string
  stamp?: number
  copyStamp?: number
  rejected?: string[]
  image?: boolean
  cut?: boolean
  existing: Existing[]
  h: Host
  p: string
  up: boolean
  items: Item[]
  destination?: string
}
export type Job = {
  batch?: string
  tab?: string
  image?: boolean
  copyStamp?: number
  id: string
  host: string
  owner: string
  upload: boolean
  path: string
  entries: Item[]
  state: string
  revision: number
  destination?: string
  actual?: string
  count?: number
  skip: boolean
  bytes: number
  total: number
  speed: number
  progress: number
  message: string
}
export function fresh(): Host {
  return {
    id: '',
    name: '',
    address: '',
    port: 22,
    user: '',
    auth: 'password',
    group: '',
    revision: 0,
    production: false,
  }
}
// Accept a destination, not a command, URL password, path or shell options.
export function destination(input: string) {
  const raw = input.trim()
  if (!raw || /[\s\\?#\u0000-\u001f\u007f]/.test(raw)) return
  const fields = /^(?:ssh:\/\/)?(?:([^:@/]+)@)?(\[[\da-f:.\%]+\]|[^:@/]+)(?::(\d{1,5}))?\/?$/i.exec(raw)
  if (!fields) {
    if (
      (/^[\da-f:.]+$/i.test(raw) && raw.includes('::')) ||
      (/^[\da-f:]+$/i.test(raw) && raw.split(':').length === 8)
    ) {
      try {
        new URL('http://[' + raw + ']')
        return { address: raw, user: undefined, port: undefined }
      } catch {
        return
      }
    }
    return
  }
  const [, user, host, num] = fields
  const port = num ? Number(num) : undefined
  if (port !== undefined && (port < 1 || port > 65535)) return
  if (host.startsWith('-') || (user && (user.startsWith('-') || user.includes('%')))) return
  if (host.includes('[') || host.includes(']')) {
    if (!host.startsWith('[') || !host.endsWith(']')) return
    try {
      new URL('http://' + host)
    } catch {
      return
    }
  }
  return { address: host.replace(/^\[|\]$/g, ''), port, user }
}
// Parse only address fields. Never pass a command line to the OS or to SSH.
// Accept the exact shape of "Copy SSH command", including an unbracketed IPv6 host.
export function connectionInput(input: string) {
  if (input.length > 2048 || /[\r\n\x00]/.test(input)) return
  const raw = input.trim()
  if (!/^ssh[ \t]/i.test(raw)) return destination(raw)
  const parts = raw.split(/[ \t]+/).slice(1)
  let port: number | undefined
  let user: string | undefined
  while (parts.length > 1) {
    const flag = parts.shift()!
    if (!/^-[pl]/.test(flag)) return
    const value = flag.slice(2) || parts.shift()
    if (!value) return
    if (flag[1] === 'p') {
      if (port !== undefined || !/^\d{1,5}$/.test(value) || +value < 1 || +value > 65535) return
      port = +value
    } else {
      if (user !== undefined || !/^[\w.][\w.-]*$/.test(value)) return
      user = value
    }
  }
  const match = /^(?:([\w.][\w.-]*)@)?([\w.\[\]:-]+)$/.exec(parts[0] || '')
  if (!match || (user && match[1])) return
  const target = destination(match[2])
  if (!target || (port && target.port)) return
  return { address: target.address, user: user || match[1], port: port || target.port }
}

export function quickTarget(input: string) {
  const raw = input.trim()
  if (!/^ssh[ \t]|[@:]|^(?:\d{1,3}\.){3}\d{1,3}$/i.test(raw)) return
  const parsed = connectionInput(input)
  if (!parsed || parsed.address.includes('%')) return
  if (/^(?:\d{1,3}\.){3}\d{1,3}$/.test(parsed.address) && parsed.address.split('.').some((n) => +n > 255))
    return
  return parsed
}
export function matchingHosts(hosts: Host[], query: string) {
  const raw = query.trim().toLowerCase()
  if (!raw) return hosts.slice()
  const q = quickTarget(query)
  if (q)
    return hosts.filter(
      (h) =>
        h.address.toLowerCase() === q.address.toLowerCase() &&
        (h.port === (q.port || 22) || /^\d+\.\d+\.\d+\.\d+$/.test(raw)) &&
        (!q.user || h.user === q.user),
    )
  const words = raw.split(/\s+/)
  return hosts.filter((h) => {
    const text = [h.name, h.group, endpoint(h)].join(' ').toLowerCase()
    return words.every((word) => text.includes(word))
  })
}
export function endpoint(h: Pick<Host, 'user' | 'address' | 'port'>) {
  return (
    h.user +
    '@' +
    (h.address.includes(':') ? '[' + h.address + ']' : h.address) +
    (h.port !== 22 ? ':' + h.port : '')
  )
}
export function folderState() {
  return {
    hidden: false,
    highlight: '',
    path: '',
    past: [] as string[],
    future: [] as string[],
    selected: [] as string[],
    filter: '',
    scroll: 0,
    anchor: '',
    entries: [] as Entry[],
    error: '',
    request: 0,
    loading: false,
    sort: 'name' as 'name' | 'size' | 'modified',
    asc: true,
  }
}
export function join(p: string, n: string) {
  return p.replace(/\/$/, '') + '/' + n
}
export function format(size: number | null) {
  if (size === null) return '—'
  if (size < 1024) return size + ' B'
  const unit = Math.min(3, Math.floor(Math.log(size) / Math.log(1024)))
  return Number((size / 1024 ** unit).toFixed(1)) + ' ' + ['B', 'KB', 'MB', 'GB'][unit]
}
export function pending(j: Job) {
  return [
    '排队中',
    '已挂起',
    '传输中',
    '正在暂停',
    '正在校验',
    '已暂停',
    '正在取消',
    '正在保存到设备',
  ].includes(j.state)
}
export function nextJob(jobs: Job[], running: ReadonlySet<string>, limit: number) {
  if (running.size >= limit) return
  return jobs.find((j) => j.state === '排队中' && !running.has(j.owner))
}
export function available(name: string, used: Set<string>) {
  let next = name,
    i = 0
  const dot = name.lastIndexOf('.'),
    base = dot > 0 ? name.slice(0, dot) : name,
    ext = dot > 0 ? name.slice(dot) : ''
  while (used.has(next)) next = base + ' (' + ++i + ')' + ext
  used.add(next)
  return next
}
export function planItems(f: Flow, skip: boolean) {
  const key = (n: string) => (f.up ? n : n.toLowerCase())
  const existing = new Map(f.existing.map((e) => [key(e.name), e]))
  const reserved = new Set<string>()
  return f.items.map((x) => {
    const k = key(x.name)
    const collision = existing.has(k) || reserved.has(k)
    const skipped = collision && skip
    if (!skipped) reserved.add(k)
    return { ...x, collision, skipped, previous: existing.get(k) }
  })
}
export function canRetry(j: Job, host: Host | undefined) {
  return j.state === '失败' && host?.id === j.owner && host.revision === j.revision
}

// Only explicit OSC 7 file URIs can drive directory following. Do not infer
// paths from prompts or interpret another machine's hostname as this one.
export function terminalDirectory(uri: string, address: string): string {
  if (uri.length > 16384) return ''
  const parts = /^file:\/\/([^/]*)(\/[^?#]*)$/i.exec(uri)
  if (!parts) return ''
  const authority = parts[1].toLowerCase()
  const host = address.toLowerCase()
  if (authority && authority !== host && authority !== '[' + host + ']') return ''
  try {
    const path = decodeURIComponent(parts[2])
    if (/[\u0000-\u001f\u007f-\u009f]/.test(path) || path.startsWith('//') || path.split('/').includes('..'))
      return ''
    return path.replace(/\/+$/, '') || '/'
  } catch {
    return ''
  }
}

export function folderCommand(path: string) {
  if (!path.startsWith('/') || /[\u0000-\u001f\u007f-\u009f]/.test(path)) return ''
  return "cd -- '" + path.replaceAll("'", "'\\''") + "'"
}
