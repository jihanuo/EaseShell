<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  ContextMenuRoot,
  ContextMenuTrigger,
  ContextMenuPortal,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSub,
  ContextMenuSubTrigger,
  ContextMenuSubContent,
  ContextMenuSeparator,
} from 'reka-ui'
import {
  ArrowDownToLine,
  ClipboardPaste,
  ArrowUpFromLine,
  FolderOpen,
  FolderPlus,
  FilePlus,
  FolderUp,
  Pencil,
  Copy,
  Trash2,
  Info,
  Eye,
  ChevronRight,
  RefreshCw,
  Files,
  FolderInput,
  ShieldCheck,
  Columns2,
  Ellipsis,
  Star,
  FileText,
  Link2,
  Search,
  ArrowRightLeft,
  Link,
} from '@lucide/vue'
import { invoke } from '@tauri-apps/api/core'
import type { Entry } from './workspace'
import { canExport, type Capabilities, type Formats } from './exchange'
import { tr, message, countLabel } from './i18n'
const props = defineProps<{
  items: Entry[]
  hidden: boolean
  dual: boolean
  caps: Capabilities
  locked: boolean
  temporary: boolean
}>()
const emit = defineEmits<{ select: [action: string]; close: [] }>()
const pasteable = ref(false)
let generation = 0
async function observe(open: boolean) {
  const epoch = ++generation
  pasteable.value = false
  if (!open || !props.caps.pasteLocalFiles) return
  try {
    const f = await invoke<Formats>('paste_formats')
    if (epoch === generation) pasteable.value = f.remote || f.files || f.image || f.text
  } catch {
    /* No clipboard access. File dialogs remain available. */
  }
}
const mac = navigator.platform.startsWith('Mac')
const mod = mac ? '⌘' : 'Ctrl+'
const pasteHint = mod + 'V'
const rows = computed(() => {
  const one = props.items.length === 1 && props.items[0]
  const actions = {
    open: ['打开', FolderOpen, mac ? '⌘↓' : 'Enter'],
    editor: ['编辑文件', Pencil],
    download: [props.items.length > 1 ? '下载所选项…' : '下载到…', ArrowDownToLine],
    after: ['下载后复制…', ClipboardPaste],
    explorer: ['复制到资源管理器', Copy, 'Ctrl+Shift+C'],
    remote: ['复制文件', Files, mod + 'C'],
    paste: ['粘贴', ClipboardPaste, pasteHint],
    pasteInto: ['粘贴到此文件夹', ClipboardPaste],
    duplicate: [props.dual ? '复制到另一栏' : '复制到…', Files],
    move: [props.dual ? '移动到另一栏' : '移动到…', FolderInput],
    other: ['在另一栏打开', Columns2],
    rename: ['重命名', Pencil, mac ? 'Return' : 'F2'],
    copy: ['复制远程路径', Copy],
    current: ['复制当前路径', Copy],
    copyName: ['复制名称', FileText],
    relative: ['复制相对路径', Link2],
    create: ['新建文件', FilePlus],
    mkdir: ['新建文件夹', FolderPlus, mac ? '⇧⌘N' : 'Ctrl+Shift+N'],
    upload: ['上传文件…', ArrowUpFromLine],
    folder: ['上传文件夹…', FolderUp],
    refresh: ['刷新', RefreshCw, 'F5'],
    hidden: [props.hidden ? '不显示隐藏文件' : '显示隐藏文件', Eye],
    chmod: ['修改权限', ShieldCheck],
    remove: ['删除…', Trash2, mac ? '⌘⌫' : 'Del'],
    details: [one ? '文件属性' : '当前目录属性', Info],
    bookmark: ['收藏此目录', Star],
    compare: ['比较当前目录', ArrowRightLeft],
    syncFolder: ['同步文件夹…', ArrowRightLeft],
    search: ['搜索子目录', Search],
    path: ['转到路径…', Link, mod + 'L'],
  } as const
  type Action = keyof typeof actions
  const usable = props.items.every((i) => i.dir || i.regular)
  function item(id: Action) {
    const [label, icon, hint] = actions[id]
    const disabled =
      (props.locked && !['refresh', 'path'].includes(id)) ||
      (['paste', 'pasteInto'].includes(id) && !pasteable.value) ||
      (!usable && ['move', 'duplicate', 'remote', 'remove', 'chmod', 'rename'].includes(id))
    return { id, label: message(label), icon, hint, disabled }
  }
  type Group = {
    id: 'more' | 'new' | 'uploads'
    label: string
    icon: typeof Ellipsis
    children: ReturnType<typeof item>[]
  }
  type Row = ReturnType<typeof item> | Group
  const group = (id: Group['id'], label: string, icon: typeof Ellipsis, keys: Action[]): Group => ({
    id,
    label,
    icon,
    children: keys.map(item),
  })
  const fileCopy = props.caps.copyRemoteWithinSession
  const secondary: Action[] = []
  const first: Row[] = []
  if (props.caps.platform !== 'android' && (!props.items.length || (one && one.dir)))
    first.push(item('syncFolder'))
  if (!props.items.length) {
    if (props.caps.pasteLocalFiles) first.push(item('paste'))
    first.push(
      props.caps.platform === 'android'
        ? item('upload')
        : group('uploads', tr('上传…'), ArrowUpFromLine, ['upload', 'folder']),
      group('new', tr('新建'), FilePlus, ['create', 'mkdir']),
      item('refresh'),
      item('hidden'),
      item('current'),
    )
    secondary.push('path', 'search')
    if (props.dual) secondary.push('compare')
  } else {
    if (one && one.dir) {
      first.push(item('open'), item('other'))
      if (props.caps.pasteLocalFiles) first.push(item('pasteInto'))
    } else if (one && one.regular) first.push(item('editor'))
    if (props.caps.platform !== 'android' || (one && one.regular)) first.push(item('download'))
    if (fileCopy) first.push(item('remote'))
    if (!one || !one.dir) first.push(item('copy'))
    if (one && !one.dir) first.push(item('rename'))
    if (!one) first.push(item('duplicate'), item('move'))
    if (props.caps.pasteRemoteIntoOs && canExport(props.items)) secondary.push('explorer')
    if (props.caps.copyDownloadedFiles) secondary.push('after')
    if (one) secondary.push('duplicate', 'move')
    if (one && one.dir) secondary.push('copy', 'rename')
    secondary.push('copyName', 'relative')
    if (one) secondary.push('chmod')
    if (one && one.dir && !props.temporary) secondary.push('bookmark')
    if (one && one.dir) secondary.push('hidden')
  }
  first.push(group('more', tr('更多'), Ellipsis, secondary))
  if (props.items.length) first.push(item('remove'))
  if (one || !props.items.length) first.push(item('details'))
  return first
})
</script>
<template>
  <ContextMenuRoot @update:open="observe">
    <ContextMenuTrigger as-child><slot /></ContextMenuTrigger>
    <ContextMenuPortal>
      <ContextMenuContent
        class="ks-pop file-pop"
        :collision-padding="8"
        @close-auto-focus.prevent="emit('close')"
      >
        <small v-if="items.length > 1">{{ countLabel('项', items.length) }}</small>
        <template v-for="row in rows" :key="row.id">
          <ContextMenuSub v-if="'children' in row">
            <ContextMenuSubTrigger
              ><component :is="row.icon" />{{ row.label }}<ChevronRight class="tail"
            /></ContextMenuSubTrigger>
            <ContextMenuPortal>
              <ContextMenuSubContent class="ks-pop file-pop" :collision-padding="8">
                <ContextMenuItem
                  v-for="item in row.children"
                  :key="item.id"
                  :disabled="item.disabled"
                  @select="emit('select', item.id)"
                >
                  <component :is="item.icon" />{{ item.label }}<kbd v-if="item.hint">{{ item.hint }}</kbd>
                </ContextMenuItem>
              </ContextMenuSubContent>
            </ContextMenuPortal>
          </ContextMenuSub>
          <template v-else>
            <ContextMenuSeparator v-if="row.id === 'remove'" class="file-rule" />
            <ContextMenuItem
              :disabled="row.disabled"
              :class="{ destructive: row.id === 'remove' }"
              @select="emit('select', row.id)"
            >
              <component :is="row.icon" />{{ row.label }}<kbd v-if="row.hint">{{ row.hint }}</kbd>
            </ContextMenuItem>
            <small v-if="row.id === 'remote'">{{ tr('可在此连接内粘贴') }}</small>
          </template>
        </template>
      </ContextMenuContent>
    </ContextMenuPortal>
  </ContextMenuRoot>
</template>
<style scoped>
.file-pop {
  min-width: 210px;
}
.file-pop kbd,
.file-pop small {
  font: var(--caption) var(--ui);
  color: var(--sub);
}
.file-pop small {
  display: block;
  padding: 0 10px 5px 35px;
}
.file-pop kbd,
.tail {
  margin-left: auto;
}
.file-rule {
  height: 1px;
  margin: 4px;
  background: var(--line);
}
.file-pop .destructive {
  color: var(--danger);
}
</style>
