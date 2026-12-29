import type { IBuffer, IMarker, Terminal } from '@xterm/xterm'

export type PickToken = { value: string; key: string; path: boolean }
export type TermAction =
  | 'upload'
  | 'paste'
  | 'download'
  | 'split'
  | 'command'
  | 'locate'
  | 'quick'
  | 'clear'
  | 'search'
  | 'previous'
  | 'next'
  | 'output'
  | 'alert'
export type Integration = { running: boolean; available: boolean; finished?: boolean; code?: number }
export type TermAPI = { focus: () => void; paste: (text: string) => void; action: (type: TermAction) => void }
export function logicalLines(buffer: IBuffer, start: number, end: number, first = 0, last?: number) {
  const lines: string[] = []
  for (let i = start; i <= end; i++) {
    const row = buffer.getLine(i)
    if (!row) break
    const continues = i < end && buffer.getLine(i + 1)?.isWrapped
    const text = row.translateToString(!continues, i === start ? first : 0, i === end ? last : undefined)
    if (row.isWrapped && lines.length) lines[lines.length - 1] += text
    else lines.push(text)
  }
  return lines
}
export function picks(lines: string[]): PickToken[] {
  const values = new Map<string, boolean>()
  const pattern =
    /(?:^|[\s=:(\[<])(?:"((?:\/|\.\/)[^"\n]+)"|'((?:\/|\.\/)[^'\n]+)'|(https?:\/\/[^\s"<>'\x00-\x1f]+)|([a-f0-9]{7,40})(?!\w)|((?:\.?\/|[\p{L}\p{N}._-]+\/)[^\s\x00-\x1f"'<>()\[\]{}]+))/giu
  for (const line of lines) {
    for (const m of line.matchAll(pattern)) {
      const s = (m[1] || m[2] || m[3] || m[4] || m[5]).replace(/[。；，,;:]+$/, '')
      if (!s || s.startsWith('//') || /[\x00-\x1f\x7f-\x9f]/.test(s)) continue
      values.set(s, !m[3] && !m[4])
      if (values.size >= 64) break
    }
    if (values.size >= 64) break
  }
  const letters = 'asdfjklghqwertyuiopzxcvbnm'
  return Array.from(values, ([value, path]) => ({ value, path })).map((item, i) => ({
    ...item,
    key:
      (values.size > letters.length ? letters[Math.floor(i / letters.length)] : '') +
      letters[i % letters.length],
  }))
}
// Keep only xterm marker references. The scrollback remains the sole source of
// output. Commands and keyboard input are never recorded.
type Point = { marker: IMarker; x: number }
type Span = { start: Point; end?: Point }
export function commandMarkers(term: Terminal, update: (state: Integration) => void) {
  const spans: Span[] = []
  let cursor = -1
  let active: Span | undefined
  function point(): Point | undefined {
    const marker = term.registerMarker(0)
    return marker ? { marker, x: term.buffer.active.cursorX } : undefined
  }
  function osc(data: string) {
    if (term.buffer.active.type !== 'normal') return true
    const [kind, code] = data.split(';')
    if (kind === 'C') {
      const start = point()
      if (!start) return true
      active = { start }
      spans.push(active)
      while (spans.length > 256) {
        const old = spans.shift()!
        old.start.marker.dispose()
        old.end?.marker.dispose()
      }
      cursor = spans.length
      update({ available: true, running: true })
    } else if (kind === 'D' && active) {
      active.end = point()
      active = undefined
      update({
        available: true,
        running: false,
        finished: true,
        code: /^\d{1,3}$/.test(code || '') ? Number(code) : undefined,
      })
    } else if (kind === 'A' && active) {
      active = undefined
      update({ available: true, running: false })
    }
    return true
  }
  function jump(delta: number) {
    if (term.buffer.active.type !== 'normal' || !spans.length) return false
    let i = Math.max(0, Math.min(spans.length - 1, cursor + delta))
    while (spans[i]?.start.marker.isDisposed) i += delta
    if (!spans[i]) return false
    cursor = i
    term.scrollToLine(spans[i].start.marker.line)
    return true
  }
  function output() {
    const span = spans[Math.min(cursor, spans.length - 1)]
    if (
      !span?.end ||
      span.start.marker.isDisposed ||
      span.end.marker.isDisposed ||
      term.buffer.active.type !== 'normal'
    )
      return
    const { start, end } = span
    const lines = logicalLines(term.buffer.active, start.marker.line, end.marker.line, start.x, end.x)
    if (lines.at(-1) === '') lines.pop()
    return lines.join('\n')
  }
  return { osc, jump, output }
}
