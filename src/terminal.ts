type Key = Pick<
  KeyboardEvent,
  'key' | 'ctrlKey' | 'shiftKey' | 'altKey' | 'metaKey' | 'isComposing' | 'keyCode'
>
export function shortcut(e: Key) {
  if (e.isComposing || e.keyCode === 229 || e.altKey || !(e.metaKey || (e.ctrlKey && e.shiftKey))) return
  switch (e.key.toLowerCase()) {
    case 'c':
      return 'copy'
    case 'v':
      return 'paste'
    case 'f':
      return 'search'
  }
}

export function confirmPaste(text: string) {
  return /[\x00-\x1f\x7f-\x9f\u2028\u2029]/.test(text)
}

export function preview(text: string) {
  return (
    text
      .slice(0, 1500)
      .replace(/\r\n?|\n/g, '↵\n')
      .replace(
        /[\x00-\x09\x0b-\x1f\x7f-\x9f\u2028-\u202e\u2066-\u2069]/g,
        (c) => '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0'),
      ) + (text.length > 1500 ? '…' : '')
  )
}

export function decodeFrame(raw: ArrayBuffer, expected: number) {
  if (raw.byteLength < 4 || new DataView(raw).getUint32(0, true) !== expected)
    throw new Error('终端输出不完整，已停止输入')
  return new Uint8Array(raw, 4)
}

type Action = { text: string } | { size: [number, number] }
// One queue per PTY. Closing the tab discards everything waiting behind the current write.
export function inputQueue(
  write: (seq: number, action: Action) => Promise<void>,
  fail: (e: unknown) => void,
) {
  const pending: Action[] = []
  let closed = false,
    sending = false,
    seq = 0
  function close() {
    closed = true
    pending.length = 0
  }
  async function flush() {
    if (sending) return
    sending = true
    try {
      while (!closed && pending.length) await write(++seq, pending.shift()!)
    } catch (e) {
      if (!closed) fail(e)
      close()
    } finally {
      sending = false
    }
  }
  return {
    close,
    send(action: Action) {
      if (closed) return
      if ('size' in action && pending.length && 'size' in pending[pending.length - 1]) pending.pop()
      pending.push(action)
      void flush()
    },
  }
}
