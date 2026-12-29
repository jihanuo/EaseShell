<script setup lang="ts">
import { ref } from 'vue'
import { Eye, EyeOff } from '@lucide/vue'
import { tr } from './i18n'

const props = defineProps<{ privateKey: boolean; placeholder?: string }>()
const secret = defineModel<string>({ required: true })
const visible = ref(false)
const input = ref<HTMLInputElement>()
defineExpose({ focus: () => input.value?.focus() })
</script>
<template>
  <div class="ks-field secret">
    <label :for="'secret-entry'">{{ props.privateKey ? tr('私钥口令（可留空）') : tr('密码') }}</label>
    <div>
      <input
        id="secret-entry"
        ref="input"
        :type="visible ? 'text' : 'password'"
        autocomplete="new-password"
        autocapitalize="off"
        :spellcheck="false"
        :placeholder="placeholder"
        v-model="secret"
        @blur="visible = false"
      />
      <button
        type="button"
        class="ico"
        :aria-label="visible ? tr('隐藏密码') : tr('显示密码')"
        :title="visible ? tr('隐藏密码') : tr('显示密码')"
        @mousedown.prevent
        @click="visible = !visible"
      >
        <component :is="visible ? EyeOff : Eye" />
      </button>
    </div>
  </div>
</template>
<style scoped>
.secret > div {
  position: relative;
}
.secret input {
  padding-right: 38px;
}
.secret button {
  position: absolute;
  right: 5px;
  top: 50%;
  transform: translateY(-50%);
}
</style>
