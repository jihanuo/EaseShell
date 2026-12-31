<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import type { Entry } from './workspace'
import { fileWindow, type RowWindow } from './fileRows'

const props = defineProps<{ items: Entry[] }>()
const emit = defineEmits<{ ready: [api: RowWindow | undefined] }>()
const frame = ref<HTMLElement>()
const ruler = ref<HTMLElement>()
const line = ref(36),
  height = ref(640),
  top = ref(0)
let box: HTMLElement | undefined
let observer: ResizeObserver | undefined
const range = computed(() => fileWindow(props.items.length, top.value, height.value, line.value))
const visible = computed(() => props.items.slice(range.value.start, range.value.end))
// A focused row can disappear while scrolling or changing directory.
// Keep keyboard navigation in this pane without moving focus from other controls.
watch(visible, (rows) => {
  const active = document.activeElement
  if (
    active instanceof HTMLElement &&
    active.dataset.file &&
    frame.value?.contains(active) &&
    !rows.some((entry) => entry.name === active.dataset.file)
  )
    box?.focus({ preventScroll: true })
})
function scroll() {
  if (!box) return
  top.value = box.scrollTop
}
function measure() {
  if (!box || !ruler.value || !box.clientHeight) return
  const actual = ruler.value.getBoundingClientRect().height
  if (actual > 0) line.value = actual
  height.value = Math.max(
    1,
    box.clientHeight - (box.querySelector<HTMLElement>('.ks-columns')?.offsetHeight || 0),
  )
  scroll()
}
function reveal(index: number, center = false, pageStep = 0) {
  if (!box || index < 0 || index >= props.items.length) return
  const start = index * line.value
  const end = start + line.value
  if (pageStep) box.scrollTop += pageStep * line.value
  if (center) box.scrollTop = start - (height.value - line.value) / 2
  else if (start < box.scrollTop) box.scrollTop = Math.floor(start)
  else if (end > box.scrollTop + height.value) box.scrollTop = Math.ceil(end - height.value)
  scroll()
}
onMounted(() => {
  box = frame.value!.parentElement!
  observer = new ResizeObserver(measure)
  observer.observe(box)
  observer.observe(ruler.value!)
  box.addEventListener('scroll', scroll, { passive: true })
  measure()
  emit('ready', { reveal, pageLength: () => Math.max(1, Math.floor(height.value / line.value) - 1) })
})
onBeforeUnmount(() => {
  box?.removeEventListener('scroll', scroll)
  observer?.disconnect()
  emit('ready', undefined)
})
</script>
<template>
  <div
    class="file-window"
    ref="frame"
    :style="{
      paddingTop: range.start * line + 'px',
      paddingBottom: (items.length - range.end) * line + 'px',
    }"
  >
    <i ref="ruler" aria-hidden="true"></i>
    <slot :visible="visible" />
  </div>
</template>
<style scoped>
.file-window {
  position: relative;
  overflow-anchor: none;
}
.file-window > i {
  position: absolute;
  pointer-events: none;
  width: 0;
  top: 0;
  left: 0;
  height: var(--entry);
  visibility: hidden;
}
</style>
