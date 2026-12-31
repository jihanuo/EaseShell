import { invoke } from '@tauri-apps/api/core'
import { toRaw } from 'vue'
import type { Entry } from './workspace'

// The same SSH connection can have several independent views. Only supersede a
// read started by this pane or dialog, never another pane or a transfer check.
const pending = new WeakMap<object, { id: string; token: string }>()

export function cancelBrowse(owner: object) {
  const key = toRaw(owner)
  const request = pending.get(key)
  if (!request) return
  pending.delete(key)
  void invoke('stop_browse', request).catch(() => {})
}

export async function browseDirectory(owner: object, id: string, path: string) {
  const key = toRaw(owner)
  cancelBrowse(key)
  const request = { id, token: crypto.randomUUID() }
  pending.set(key, request)
  try {
    const result = await invoke<[string, Entry[]]>('browse', { ...request, path })
    if (pending.get(key) === request) return result
  } catch (e) {
    // Late successes and failures are both obsolete after a switch or close.
    if (pending.get(key) === request) throw e
  } finally {
    if (pending.get(key) === request) pending.delete(key)
  }
}
