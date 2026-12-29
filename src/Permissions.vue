<script setup lang="ts">
import { tr } from './i18n'
const mode = defineModel<string>({ required: true })
const groups = ['所有者', '用户组', '其他用户'] as const
const rights = ['读取', '写入', '执行'] as const
function flag(row: number, col: number) {
  return 1 << (8 - row * 3 - col)
}
function toggle(row: number, col: number) {
  mode.value = (parseInt(mode.value, 8) ^ flag(row, col)).toString(8).padStart(3, '0')
}
</script>
<template>
  <table class="access-grid">
    <thead>
      <tr>
        <th></th>
        <th v-for="right in rights" :key="right">{{ tr(right) }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="(group, i) in groups" :key="group">
        <th>{{ tr(group) }}</th>
        <td v-for="(right, j) in rights" :key="right">
          <input
            type="checkbox"
            :aria-label="tr(group) + ' · ' + tr(right)"
            :disabled="!/^[0-7]{3}$/.test(mode)"
            :checked="!!(parseInt(mode, 8) & flag(i, j))"
            @change="toggle(i, j)"
          />
        </td>
      </tr>
    </tbody>
  </table>
  <label class="ks-field"
    >{{ tr('权限值') }}<input v-model="mode" inputmode="numeric" maxlength="3" required pattern="[0-7]{3}"
  /></label>
</template>
<style scoped>
.access-grid {
  width: 100%;
  margin: 12px 0;
  border-collapse: collapse;
  font-size: var(--small);
}
th,
td {
  text-align: center;
  padding: 7px 3px;
  border-bottom: 1px solid var(--line);
  font-weight: 400;
}
th:first-child {
  text-align: left;
}
input[type='checkbox'] {
  width: 16px;
  height: 16px;
  accent-color: var(--accent);
  cursor: pointer;
}
</style>
