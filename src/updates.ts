import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
export const available = ref(''),
  phase = ref(''),
  automatic = ref(enabled())
export function enabled() {
  try {
    return localStorage.getItem('ease-auto-update') === 'yes'
  } catch {
    return false
  }
}
export const mode = ref(navigator.platform.startsWith('Win') ? '' : 'other')
export function toggle() {
  try {
    localStorage.setItem('ease-auto-update', automatic.value ? 'no' : 'yes')
    automatic.value = !automatic.value
  } catch {
    phase.value = 'error'
  }
}
export async function check(background = false, install = false) {
  if (
    phase.value === 'checking' ||
    phase.value === 'installing' ||
    (background && (!automatic.value || phase.value))
  )
    return
  phase.value = install ? 'installing' : 'checking'
  try {
    const next = await invoke<string>('release_info', {
      action: install ? 'install' : 'check',
      expected: available.value,
    })
    if (typeof next !== 'string') throw Error()
    available.value = next
    phase.value = next ? 'available' : 'latest'
  } catch (e) {
    phase.value = e === 'busy' ? 'busy' : background ? '' : 'error'
  }
}
export async function openLink(page: string) {
  try {
    await invoke('release_link', { page })
  } catch {
    phase.value = 'error'
  }
}
