<script setup lang="ts">
import { computed } from 'vue'
import {
  ArrowUpFromLine,
  ArrowDownToLine,
  ArrowUpDown,
  FolderOpen,
  Pause,
  Play,
  X,
  Trash2,
  Copy,
} from '@lucide/vue'
import type { Job } from './workspace'
import { format, pending } from './workspace'
import { message, tr } from './i18n'

const props = defineProps<{ jobs: Job[] }>()
defineEmits<{
  control: [job: Job, action: 'pause' | 'resume' | 'cancel']
  locate: [job: Job]
  remove: [job: Job]
  copy: [job: Job]
}>()
const groups = computed(() => [
  { title: tr('进行中'), items: props.jobs.filter(pending) },
  { title: tr('最近任务'), items: props.jobs.filter((j) => !pending(j)).reverse() },
])
</script>
<template>
  <section class="phone-scroll p-transfers">
    <div v-if="!jobs.length" class="p-empty">
      <ArrowUpDown />
      <h2>{{ tr('暂无传输任务') }}</h2>
      <p>{{ tr('从主机的文件页上传或下载。') }}</p>
    </div>
    <template v-for="g in groups" :key="g.title">
      <section class="p-group" v-if="g.items.length">
        <h2>
          {{ g.title }} <small>{{ g.items.length }}</small>
        </h2>
        <article v-for="j of g.items" :key="j.id">
          <div class="p-row">
            <span class="p-glyph"
              ><component
                :is="j.upload ? ArrowUpFromLine : ArrowDownToLine"
                :aria-label="j.upload ? tr('上传') : tr('下载')"
            /></span>
            <div class="job-details">
              <strong>{{ j.actual || j.entries[0].name }}</strong>
              <small>{{ j.host }} · {{ j.path }}</small>
            </div>
            <template v-if="pending(j)">
              <template v-if="j.state !== '正在保存到设备'">
                <button
                  class="p-ico"
                  :aria-label="tr('暂停')"
                  v-if="['传输中', '排队中'].includes(j.state)"
                  @click="$emit('control', j, 'pause')"
                >
                  <Pause />
                </button>
                <button
                  class="p-ico"
                  :aria-label="tr('继续')"
                  v-else-if="['已暂停', '已挂起'].includes(j.state)"
                  @click="$emit('control', j, 'resume')"
                >
                  <Play />
                </button>
                <button
                  class="p-ico"
                  :aria-label="tr('取消传输')"
                  :disabled="j.state === '正在取消'"
                  @click="$emit('control', j, 'cancel')"
                >
                  <X />
                </button>
              </template>
            </template>
            <template v-else>
              <button
                class="p-ico"
                v-if="j.state === '已完成'"
                :aria-label="tr('定位远端')"
                @click="$emit('locate', j)"
              >
                <FolderOpen />
              </button>
              <button
                class="p-ico"
                v-if="j.message"
                :aria-label="tr('复制错误信息')"
                @click="$emit('copy', j)"
              >
                <Copy />
              </button>
              <button class="p-ico" :aria-label="tr('移除记录')" @click="$emit('remove', j)">
                <Trash2 />
              </button>
            </template>
          </div>
          <progress v-if="pending(j)" :value="j.total ? j.progress : undefined" max="100"></progress>
          <div class="job-status" :class="{ 'p-danger': j.message && j.state !== '已取消' }">
            <span>{{ message(j.state) }}</span>
            <span v-if="j.speed > 0 && j.state === '传输中'">{{ format(Math.round(j.speed)) }}/s</span>
            <span v-if="pending(j)">{{ format(j.bytes) }} {{ j.total ? '/ ' + format(j.total) : '' }}</span>
          </div>
          <p v-if="j.message && j.state !== '已取消'">{{ message(j.message) }}</p>
        </article>
      </section>
    </template>
  </section>
</template>
<style scoped>
article {
  border-bottom: 1px solid var(--line);
  padding: 4px 0 14px;
}
.p-row {
  gap: 3px;
}
.job-details {
  min-width: 0;
  flex: 1;
  margin-left: 8px;
}
.job-details strong,
.job-details small {
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.job-details small {
  color: var(--sub);
  margin-top: 4px;
}
progress {
  display: block;
  width: 100%;
  height: 5px;
  accent-color: var(--accent);
  margin-bottom: 9px;
}
.job-status {
  font-size: var(--caption);
  display: flex;
  gap: 10px;
}
.job-status span:first-child {
  margin-right: auto;
}
p {
  margin-top: 7px;
  overflow-wrap: anywhere;
  color: var(--sub);
  font-size: var(--small);
}
</style>
