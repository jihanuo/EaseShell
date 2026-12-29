<script setup lang="ts">
import { ref } from 'vue'
import {
  DialogRoot,
  DialogContent,
  DialogPortal,
  DialogOverlay,
  DialogTitle,
  DialogDescription,
} from 'reka-ui'
import { X } from '@lucide/vue'
import { tr } from './i18n'
defineProps<{ title: string; detail?: string }>()
const emit = defineEmits<{ close: [] }>()
const shift = ref(0)
let start = 0
function begin(e: PointerEvent) {
  start = e.clientY
  ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
}
function move(e: PointerEvent) {
  if ((e.currentTarget as HTMLElement).hasPointerCapture(e.pointerId))
    shift.value = Math.max(0, e.clientY - start)
}
function end() {
  if (shift.value > 62) emit('close')
  shift.value = 0
}
</script>
<template>
  <DialogRoot open @update:open="!$event && emit('close')">
    <DialogPortal>
      <DialogOverlay class="ks-overlay phone-dim" />
      <DialogContent
        class="phone-sheet"
        :style="{ transform: 'translateY(' + shift + 'px)' }"
        @open-auto-focus.prevent
        @close-auto-focus.prevent
      >
        <div
          class="phone-handle"
          @pointerdown="begin"
          @pointermove="move"
          @pointerup="end"
          @pointercancel="shift = 0"
        ></div>
        <header>
          <div>
            <DialogTitle>{{ title }}</DialogTitle><DialogDescription>{{
              detail || tr('可用操作')
            }}</DialogDescription>
          </div>
          <button class="p-ico" :aria-label="tr('关闭')" @click="emit('close')"><X /></button>
        </header>
        <div class="phone-choices"><slot /></div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
