export type End = { id: string; path: string; label?: string }
export type SyncHost = { name: string; id: string; address: string; paths: string[]; generation?: string }
export type SyncStart = { from?: End; to?: End }
export type Task = { ends: End[]; exclude: string; strict: boolean }
export type Row = { index: number; path: string; size: string; action: string }
export const safe = (x: Row) => ['mkdir', 'create', 'update'].includes(x.action)
export const allowed = (x: Row) => safe(x) || x.action === 'replace' || x.action === 'conflict'
export const replacing = (x: Row) => ['replace', 'conflict', 'update'].includes(x.action)

export function remotePath(path: string) {
  return (
    path.startsWith('/') &&
    !path.startsWith('//') &&
    !/[\x00-\x1f\x7f-\x9f]/.test(path) &&
    !path.split('/').includes('..')
  )
}
export function overlaps(ends: End[]) {
  const [a, b] = ends
  if (!a?.id || a.id !== b?.id || !a.path || !b.path) return false
  const [x, y] = ends.map((e) =>
    e.path
      .split('/')
      .filter((p) => p && p !== '.')
      .join('/'),
  )
  return !x || !y || x === y || x.startsWith(y + '/') || y.startsWith(x + '/')
}

// A single checkbox update must not clone a 100,000-element Set or walk the full tree.
export class Selection {
  readonly ids = new Set<number>()
  bytes = 0
  replacements = 0

  set(row: Row, checked: boolean) {
    if (!allowed(row) || checked === this.ids.has(row.index)) return
    if (checked) this.ids.add(row.index)
    else this.ids.delete(row.index)
    if (replacing(row)) this.replacements += checked ? 1 : -1
    this.bytes += (checked ? 1 : -1) * Number(row.size)
  }

  static defaults(rows: Row[]) {
    const selected = new Selection()
    for (const row of rows) if (safe(row)) selected.set(row, true)
    return selected
  }
}

export function counts(rows: Row[]) {
  const result = new Map<string, number>()
  for (const row of rows) result.set(row.action, (result.get(row.action) || 0) + 1)
  return result
}
export function matches(rows: Row[], filter: string, query: string, selected?: Set<number>) {
  const part = query.trim().toLowerCase()
  if (!filter && !part && !selected) return rows
  return rows.filter(
    (row) =>
      (!filter || row.action === filter) &&
      (!selected || selected.has(row.index)) &&
      (!part || row.path.toLowerCase().includes(part)),
  )
}

// Restored local labels are hints only. A picker-issued grant is never persisted.
export function restoreTasks(value: string): Task[] {
  try {
    const raw: unknown = JSON.parse(value)
    if (!Array.isArray(raw)) return []
    return raw
      .slice(0, 25)
      .filter(
        (task): task is Task =>
          Array.isArray(task?.ends) &&
          task.ends.length === 2 &&
          typeof task.exclude === 'string' &&
          task.ends.every(
            (e: End) =>
              typeof e?.id === 'string' &&
              typeof e.path === 'string' &&
              (e.label === undefined || typeof e.label === 'string'),
          ),
      )
      .map((task) => ({
        ends: task.ends.map((e) => ({ id: e.id, path: e.id ? e.path : '', label: e.label })),
        strict: task.strict !== false,
        exclude: task.exclude,
      }))
  } catch {
    return []
  }
}
