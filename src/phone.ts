import type { Host } from './workspace'
export type PhonePage = 'hosts' | 'sessions' | 'settings' | 'work' | 'transfers'
export type PhoneSession = {
  id: string
  h: Host
  title?: string
  ended: string
  ready: boolean
  attention?: boolean
  pending?: unknown
}
export type PhoneCommand =
  | 'new'
  | 'edit'
  | 'pin'
  | 'delete'
  | 'clone'
  | 'connect'
  | 'files'
  | 'extra'
  | 'queue'
  | 'quick'
  | 'import'
  | 'reset'
  | 'library'
  | 'rename'
  | 'disconnect'
  | 'group'
  | 'save'
  | 'reconnect'
export type PhoneTarget = { cmd: PhoneCommand; host?: Host }
export function inputHeight(height: number, visible?: number) {
  if (!visible || visible <= 0) return Math.round(height)
  return Math.round(Math.min(height, visible))
}
