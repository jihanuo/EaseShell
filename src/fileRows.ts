import type { Entry } from './workspace'

export type RowWindow = {
  reveal: (index: number, center?: boolean, pageStep?: number) => void
  pageLength: () => number
}

// Use fixed row heights from the active theme, including fractional font sizes.
export function fileWindow(count: number, top: number, height: number, line: number) {
  if (count <= 80) return { start: 0, end: count }
  const page = Math.max(1, Math.ceil(height / line))
  const first = Math.min(Math.max(0, count - page), Math.max(0, Math.floor(top / line)))
  return { start: Math.max(0, first - 10), end: Math.min(count, first + page + 11) }
}

export function sortEntries(
  entries: Entry[],
  field: 'name' | 'size' | 'modified',
  asc: boolean,
  foldersFirst: boolean,
  collator: Intl.Collator,
) {
  const direction = asc ? 1 : -1
  return entries.slice().sort((a, b) => {
    if (foldersFirst && a.dir !== b.dir) return a.dir ? -1 : 1
    return (
      direction * (field === 'name' ? collator.compare(a.name, b.name) : (a[field] ?? 0) - (b[field] ?? 0))
    )
  })
}

export function nextFileIndex(key: string, at: number, count: number, page: number) {
  if (!count) return -1
  switch (key) {
    case 'Home':
      return 0
    case 'End':
      return count - 1
    case 'ArrowDown':
      return Math.min(count - 1, at + 1)
    case 'ArrowUp':
      return at < 0 ? count - 1 : Math.max(0, at - 1)
    case 'PageDown':
      return Math.min(count - 1, Math.max(0, at) + page)
    case 'PageUp':
      return Math.max(0, at - page)
    default:
      return -1
  }
}
