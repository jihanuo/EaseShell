<script setup lang="ts">
import { computed } from 'vue'
import { Settings, Minus, Plus, X } from '@lucide/vue'
import { PopoverContent, PopoverPortal, PopoverRoot, PopoverTrigger, PopoverClose } from 'reka-ui'
import { tr, language, uiSize, terminalSize } from './i18n'

defineProps<{ terminal: boolean }>()
const open = defineModel<boolean>('open', { required: true })
const sizes = computed(() => [
  {
    label: tr('界面字号'),
    decrease: tr('减小界面字号'),
    increase: tr('增大界面字号'),
    size: uiSize,
    min: 14,
    max: 18,
  },
  {
    label: tr('终端字号'),
    decrease: tr('减小终端字号'),
    increase: tr('增大终端字号'),
    size: terminalSize,
    min: 12,
    max: 28,
  },
])
function reset() {
  uiSize.value = 15
  terminalSize.value = 16
}
</script>

<template>
  <PopoverRoot v-model:open="open" modal>
    <PopoverTrigger class="ico" :aria-label="tr('设置')" :title="tr('设置')"><Settings /></PopoverTrigger>
    <PopoverPortal>
      <PopoverContent
        class="ks-pop preferences"
        side="top"
        align="end"
        :side-offset="7"
        :collision-padding="10"
        :aria-label="tr('设置')"
        @close-auto-focus="terminal && $event.preventDefault()"
      >
        <header>
          <strong>{{ tr('设置') }}</strong>
          <PopoverClose class="ico" :aria-label="tr('关闭设置')"><X /></PopoverClose>
        </header>
        <div>
          <span>{{ tr('界面语言') }}</span>
          <div class="languages" role="group" :aria-label="tr('界面语言')">
            <button lang="zh-CN" :aria-pressed="language === 'zh-CN'" @click="language = 'zh-CN'">
              简体中文
            </button>
            <button lang="en" :aria-pressed="language === 'en'" @click="language = 'en'">English</button>
          </div>
        </div>
        <div v-for="item in sizes" :key="item.min">
          <span>{{ item.label }}</span>
          <div class="stepper" role="group" :aria-label="item.label">
            <button
              class="ico"
              :aria-label="item.decrease"
              :disabled="item.size.value <= item.min"
              @click="item.size.value--"
            >
              <Minus />
            </button>
            <output>{{ item.size.value }} px</output>
            <button
              class="ico"
              :aria-label="item.increase"
              :disabled="item.size.value >= item.max"
              @click="item.size.value++"
            >
              <Plus />
            </button>
          </div>
        </div>
        <footer>
          <button class="ks-link" :disabled="uiSize === 15 && terminalSize === 16" @click="reset">
            {{ tr('恢复默认字号') }}
          </button>
        </footer>
      </PopoverContent>
    </PopoverPortal>
  </PopoverRoot>
</template>

<style scoped>
:global(.ks-pop.preferences) {
  padding: 12px 16px;
  width: min(calc(17em + 60px), calc(100vw - 20px));
  font-size: var(--ui-size);
  max-height: min(100dvh - 24px, var(--reka-popover-content-available-height));
  overflow: auto;
}
.preferences > div,
.preferences header,
.preferences footer,
.languages,
.stepper {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}
.preferences header {
  margin: 0 -4px 8px 0;
}
.preferences > div {
  min-height: 44px;
  flex-wrap: wrap;
}
.preferences strong {
  font-weight: 600;
}
.preferences footer {
  margin-top: 8px;
  border-top: 1px solid var(--line);
  padding-top: 10px;
  justify-content: flex-end;
}
.preferences footer button,
.languages {
  font-size: var(--small);
}
.languages {
  gap: 2px;
  padding: 3px;
  background: var(--wash);
  border-radius: 6px;
}
.languages button {
  padding: 4px 9px;
  color: var(--sub);
  min-height: 28px;
}
.languages button[aria-pressed='true'] {
  background: var(--paper);
  color: var(--ink);
  box-shadow: 0 0 0 1px var(--edge);
}
.languages button:hover {
  color: var(--ink);
}
.stepper {
  gap: 8px;
}
.stepper .ico {
  background: var(--wash);
  color: var(--body);
}
.stepper .ico:hover {
  background: var(--select);
}
.stepper output {
  min-width: 3.2em;
  text-align: center;
  font-variant-numeric: tabular-nums;
}
</style>
