<script setup lang="ts">
import { tr } from './i18n'
import { computed, ref, onBeforeUnmount } from 'vue'
import { Check, Palette } from '@lucide/vue'
import { PopoverRoot, PopoverTrigger, PopoverPortal, PopoverContent } from 'reka-ui'
import { terminalThemes, terminalScheme } from './terminalThemes'

const props = defineProps<{ dark: boolean; terminal?: boolean }>()
const choice = defineModel<string>({ required: true })
const emit = defineEmits<{ preview: [id: string | null] }>()
const open = ref(false)
const list = ref<HTMLElement>()
const candidate = ref('auto')
const items = computed(() => [
  { ...terminalScheme('auto', props.dark), id: 'auto', name: tr('跟随应用') },
  ...terminalThemes,
])
const sample = computed(() => terminalScheme(candidate.value, props.dark).colors)
const name = computed(() => items.value.find((t) => t.id === choice.value)?.name)

function preview(id: string) {
  candidate.value = id
  emit('preview', id)
}
function toggle(value: boolean) {
  open.value = value
  if (value) preview(choice.value)
  else emit('preview', null)
}
function select(id: string) {
  choice.value = id
  toggle(false)
}
function focusCurrent() {
  list.value?.querySelector<HTMLButtonElement>('[data-candidate=true]')?.focus()
}
function navigate(e: KeyboardEvent) {
  const rows = items.value
  const index = rows.findIndex((t) => t.id === candidate.value)
  let next = index
  switch (e.key) {
    case 'ArrowUp':
      next = (index + rows.length - 1) % rows.length
      break
    case 'ArrowDown':
      next = (index + 1) % rows.length
      break
    case 'Home':
      next = 0
      break
    case 'End':
      next = rows.length - 1
      break
    case 'Enter':
    case ' ':
      e.preventDefault()
      if (!e.repeat) select(candidate.value)
      return
    default:
      return
  }
  e.preventDefault()
  list.value?.querySelectorAll('button')[next]?.focus()
  preview(rows[next].id)
}
onBeforeUnmount(() => {
  if (open.value) emit('preview', null)
})
</script>
<template>
  <PopoverRoot :open="open" modal @update:open="toggle">
    <PopoverTrigger class="ico theme-trigger" :aria-label="tr('终端主题')" :title="tr('终端主题 · ') + name">
      <Palette />
    </PopoverTrigger>
    <PopoverPortal>
      <PopoverContent
        class="ks-pop theme-picker"
        :side="terminal ? 'bottom' : 'top'"
        :align="terminal ? 'end' : 'start'"
        :side-offset="7"
        :collision-padding="10"
        :aria-label="tr('选择终端主题')"
        @open-auto-focus.prevent="focusCurrent"
        @close-auto-focus="terminal && $event.preventDefault()"
        @keydown="navigate"
      >
        <div class="theme-heading">
          <strong>{{ tr('终端主题') }}</strong><span>{{ tr('应用到所有终端') }}</span>
        </div>
        <div
          class="theme-example"
          :style="{ background: sample.background, color: sample.foreground }"
          aria-hidden="true"
        >
          <div>
            <span :style="{ color: sample.green }">demo@dev</span>
            <span :style="{ color: sample.blue }">~/ease</span>
            <span :style="{ color: sample.magenta }">(main)</span>
          </div>
          <div>
            <span :style="{ color: sample.cyan }">$</span> git status
            <span :style="{ color: sample.yellow }">-sb</span><i :style="{ background: sample.cursor }"></i>
          </div>
        </div>
        <div class="theme-list" ref="list">
          <button
            v-for="item of items"
            :key="item.id"
            :aria-label="item.name"
            :aria-current="choice === item.id"
            :data-candidate="candidate === item.id"
            :tabindex="candidate === item.id ? 0 : -1"
            @focus="preview(item.id)"
            @pointermove="candidate !== item.id && $event.pointerType !== 'touch' && preview(item.id)"
            @click="select(item.id)"
          >
            <span class="theme-mark"><Check v-if="choice === item.id" /></span>{{ item.name }}
            <span class="theme-swatches" :style="{ background: item.colors.background }" aria-hidden="true">
              <i
                v-for="color in [
                  item.colors.red,
                  item.colors.yellow,
                  item.colors.green,
                  item.colors.cyan,
                  item.colors.blue,
                  item.colors.magenta,
                ]"
                :key="color"
                :style="{ background: color }"
              ></i>
            </span>
          </button>
        </div>
      </PopoverContent>
    </PopoverPortal>
  </PopoverRoot>
</template>
<style scoped>
.theme-trigger[data-state='open'] {
  color: var(--ink);
  background: var(--select);
}
:global(.ks-pop.theme-picker) {
  width: min(21rem, calc(100vw - 24px));
  padding: 6px;
  display: flex;
  flex-direction: column;
  max-height: min(calc(100dvh - 24px), var(--reka-popover-content-available-height));
}
.theme-heading {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin: 6px 8px 10px;
}
.theme-heading strong {
  font-weight: 600;
}
.theme-heading > span {
  font-size: var(--caption);
  color: var(--sub);
}
.theme-example {
  flex: none;
  margin: 0 4px 7px;
  padding: 10px 14px;
  font: var(--ui-size)/1.55 var(--mono);
  border-radius: 5px;
  user-select: none;
  box-shadow: inset 0 0 0 1px #80808018;
}
.theme-example i {
  display: inline-block;
  vertical-align: text-bottom;
  width: 7px;
  height: 15px;
  margin-left: 6px;
}
.theme-example > div:first-child {
  display: flex;
  gap: 1ch;
}
.theme-list {
  overflow: auto;
  min-height: 0;
  scrollbar-width: thin;
  scrollbar-color: var(--edge) transparent;
}
.theme-list button {
  display: flex;
  width: 100%;
  height: max(32px, 2rem);
  justify-content: flex-start;
  padding: 0 7px;
  gap: 6px;
  font-size: var(--small);
  color: var(--body);
}
.theme-list button[data-candidate='true'] {
  background: var(--select);
  color: var(--ink);
}
.theme-list button[data-candidate='false']:focus-visible {
  outline: none;
}
.theme-list button:first-child {
  margin-bottom: 5px;
}
.theme-mark {
  width: 15px;
  display: flex;
  color: var(--accent);
}
.theme-mark svg {
  width: 14px;
  height: 14px;
  stroke-width: 2.2;
}
.theme-swatches {
  display: flex;
  gap: 3px;
  margin-left: auto;
  padding: 5px 6px;
  border-radius: 4px;
  box-shadow: inset 0 0 0 1px #80808024;
}
.theme-swatches i {
  width: 8px;
  height: 8px;
  border-radius: 1.5px;
}
@media (pointer: coarse) {
  .theme-list button {
    height: 42px;
  }
}
</style>
