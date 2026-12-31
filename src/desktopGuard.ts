import { language } from './i18n'
export function desktopGuard() {
  let menu: HTMLElement | undefined
  const clear = () => {
    menu?.remove()
    menu = undefined
  }
  function context(e: MouseEvent) {
    if (e.defaultPrevented) return
    // Reka opens the keyboard-triggered file menu on nextTick. A synthetic
    // event has no native browser menu and must remain uncancelled.
    if (!e.isTrusted && (e.target as Element)?.closest?.('.ks-list')) return
    e.preventDefault()
    clear()
    const field = e.target
    if (
      !(field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement) ||
      field.disabled ||
      field.closest('.xterm')
    )
      return
    if (
      field instanceof HTMLInputElement &&
      !['text', 'search', 'url', 'tel', 'password', 'email', 'number'].includes(field.type)
    )
      return
    const popup = document.createElement('div')
    menu = popup
    popup.className = 'ks-pop text-actions'
    popup.setAttribute('role', 'menu')
    popup.popover = 'auto'
    const en = language.value === 'en'
    const selected = field.selectionStart !== field.selectionEnd
    for (const [zh, label, cmd] of [
      ['撤销', 'Undo', 'undo'],
      ['剪切', 'Cut', 'cut'],
      ['复制', 'Copy', 'copy'],
      ['粘贴', 'Paste', 'paste'],
      ['全选', 'Select all', 'selectAll'],
    ]) {
      if (field.type === 'password' && ['copy', 'cut'].includes(cmd)) continue
      if (field.readOnly && !['copy', 'selectAll'].includes(cmd)) continue
      const b = document.createElement('button')
      b.type = 'button'
      b.setAttribute('role', 'menuitem')
      b.textContent = en ? label : zh
      b.disabled = ['copy', 'cut'].includes(cmd) && !selected
      b.onmousedown = (ev) => ev.preventDefault()
      b.onclick = async () => {
        clear()
        field.focus()
        if (cmd === 'paste') {
          try {
            const text = await navigator.clipboard.readText()
            if (document.activeElement === field) document.execCommand('insertText', false, text)
          } catch {
            field.title = en ? 'Paste with Ctrl+V' : '请按 Ctrl+V 粘贴'
          }
        } else if (cmd === 'selectAll') field.select()
        else document.execCommand(cmd)
      }
      popup.append(b)
    }
    ;(field.closest('dialog,[role=dialog]') || document.body).append(popup)
    popup.showPopover()
    const rect = field.getBoundingClientRect()
    popup.style.left =
      Math.max(0, Math.min(e.clientX || rect.left, innerWidth - popup.offsetWidth - 6)) + 'px'
    popup.style.top =
      Math.max(0, Math.min(e.clientY || rect.bottom, innerHeight - popup.offsetHeight - 6)) + 'px'
    popup.ontoggle = () => {
      if (!popup.matches(':popover-open')) popup.remove()
    }
  }
  function key(e: KeyboardEvent) {
    if (e.defaultPrevented || e.isComposing) return
    const k = e.key.toLowerCase()
    if (k === 'f5' || ((e.ctrlKey || e.metaKey) && ['r', 's', 'p', 'u'].includes(k))) e.preventDefault()
  }
  document.addEventListener('contextmenu', context)
  window.addEventListener('keydown', key)
  return () => {
    clear()
    document.removeEventListener('contextmenu', context)
    window.removeEventListener('keydown', key)
  }
}
