<script setup lang="ts">
import { tr } from './i18n'
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'

const emit = defineEmits<{ notice: [error: unknown] }>()
const frame = getCurrentWindow()
const maximized = ref(false)
let resizeTimer: number
async function syncFrame() {
  try {
    maximized.value = await frame.isMaximized()
  } catch (e) {
    emit('notice', e)
  }
}
function onResize() {
  clearTimeout(resizeTimer)
  resizeTimer = window.setTimeout(syncFrame, 80)
}
onMounted(() => {
  void syncFrame()
  window.addEventListener('resize', onResize)
})
onBeforeUnmount(() => {
  clearTimeout(resizeTimer)
  window.removeEventListener('resize', onResize)
})
</script>
<template>
  <div class="ks-caption" role="group" :aria-label="tr('窗口控制')">
    <button
      :aria-label="tr('最小化')"
      :title="tr('最小化')"
      @click="frame.minimize().catch((e) => emit('notice', e))"
    >
      <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M1 6.5h10" /></svg>
    </button>
    <button
      :aria-label="maximized ? tr('还原') : tr('最大化')"
      :title="maximized ? tr('还原') : tr('最大化')"
      @click="
        frame
          .toggleMaximize()
          .then(syncFrame)
          .catch((e) => emit('notice', e))
      "
    >
      <svg viewBox="0 0 12 12" aria-hidden="true">
        <path v-if="maximized" d="M3.5 3.5v-2h7v7h-2M1.5 3.5h7v7h-7z" />
        <path v-else d="M1.5 1.5h9v9h-9z" />
      </svg>
    </button>
    <button
      :aria-label="tr('关闭窗口')"
      :title="tr('关闭窗口')"
      @click="frame.close().catch((e) => emit('notice', e))"
    >
      <svg viewBox="0 0 12 12" aria-hidden="true"><path d="m1 1 10 10M11 1 1 11" /></svg>
    </button>
  </div>
</template>
