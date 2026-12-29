<script setup lang="ts">
import { computed, nextTick, ref, watch, type Component } from 'vue'
import { Search, CornerDownLeft } from '@lucide/vue'
import { DialogRoot, DialogPortal, DialogOverlay, DialogContent, DialogTitle } from 'reka-ui'
import { tr } from './i18n'

export interface WorkspaceCommand {
  title: string
  detail?: string
  icon: Component
  run: () => unknown
}
const props = defineProps<{ commands: WorkspaceCommand[] }>()
const open = defineModel<boolean>('open', { required: true })
const query = ref('')
const selected = ref(0)
const list = ref<HTMLElement>()
const matches = computed(() => {
  const words = query.value.trim().toLowerCase().split(/\s+/)
  return props.commands.filter((c) => {
    const haystack = [c.title, c.detail].join(' ').toLowerCase()
    return words.every((w) => haystack.includes(w))
  })
})
watch(open, () => {
  query.value = ''
  selected.value = 0
})
watch(query, () => {
  selected.value = 0
  list.value?.scrollTo(0, 0)
})
function pick(item?: WorkspaceCommand) {
  if (!item || !open.value) return
  open.value = false
  // Update the active view in the same render as the close. Otherwise the
  // previous terminal can briefly regain focus and steal input from the new one.
  item.run()
}
function navigate(event: KeyboardEvent) {
  if (event.isComposing) return
  if (event.key === 'Enter') {
    event.preventDefault()
    if (!event.repeat) pick(matches.value[selected.value])
    return
  }
  if (!['ArrowUp', 'ArrowDown'].includes(event.key) || !matches.value.length) return
  event.preventDefault()
  const size = matches.value.length
  selected.value = (selected.value + (event.key === 'ArrowUp' ? -1 : 1) + size) % size
  nextTick(() => list.value?.children[selected.value]?.scrollIntoView({ block: 'nearest' }))
}
</script>
<template>
  <DialogRoot v-model:open="open">
    <DialogPortal>
      <DialogOverlay class="ks-overlay" />
      <DialogContent
        class="ks-modal palette"
        :aria-describedby="undefined"
        @close-auto-focus.prevent
        @keydown="navigate"
      >
        <DialogTitle class="sr-command">{{ tr('命令面板') }}</DialogTitle>
        <div class="query">
          <Search />
          <input
            v-model="query"
            role="combobox"
            :aria-label="tr('搜索操作、标签或主机')"
            aria-expanded="true"
            aria-controls="workspace-actions"
            :aria-activedescendant="matches[selected] ? 'cmd-' + selected : undefined"
            autocomplete="off"
            spellcheck="false"
            :placeholder="tr('搜索操作、标签或主机')"
          />
          <kbd>Esc</kbd>
        </div>
        <div ref="list" class="results" role="listbox" id="workspace-actions" :aria-label="tr('命令面板')">
          <button
            v-for="(item, i) in matches"
            :key="i"
            :id="'cmd-' + i"
            role="option"
            tabindex="-1"
            @pointermove="selected = i"
            :aria-selected="selected === i"
            @pointerdown.prevent
            @click="pick(item)"
          >
            <component :is="item.icon" /><span>{{ item.title }}</span>
            <small v-if="item.detail">{{ item.detail }}</small>
            <CornerDownLeft v-if="selected === i" />
          </button>
        </div>
        <p v-if="!matches.length">{{ tr('无匹配') }}</p>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
<style scoped>
.sr-command {
  position: absolute;
  clip-path: inset(50%);
  width: 1px;
  height: 1px;
  overflow: hidden;
}
.ks-modal.palette {
  width: min(570px, 92vw);
  top: 14vh !important;
  transform: translateX(-50%);
  padding: 0;
  overflow: hidden;
}
.query,
.results button {
  display: flex;
  gap: 12px;
  align-items: center;
}
.query {
  padding: 10px 16px;
  border-bottom: 1px solid var(--line);
  color: var(--sub);
}
.query input {
  flex: 1;
  min-width: 0;
  border: none;
  background: transparent;
  box-shadow: none;
  outline: none;
  font-size: calc(var(--ui-size) + 1px);
  padding: 6px 0;
  margin: 0;
  color: var(--ink);
}
.results {
  max-height: 54vh;
  overflow-y: auto;
  padding: 6px;
}
.results button {
  width: 100%;
  text-align: left;
  min-height: 38px;
  color: var(--ink);
  padding: 7px 10px;
  border-radius: 4px;
}
.results button[aria-selected='true'] {
  background: var(--select);
}
.results span,
small {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.results span {
  flex: 1;
}
.results small,
kbd {
  max-width: 44%;
  color: var(--sub);
  font-size: var(--caption);
}
.palette svg {
  width: 16px;
  height: 16px;
  color: var(--sub);
  flex: none;
}
.palette p {
  margin: 12px 16px 20px;
  color: var(--sub);
}
</style>
