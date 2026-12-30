<script setup lang="ts">
import { computed, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import {
  DialogRoot,
  DialogPortal,
  DialogOverlay,
  DialogContent,
  DialogTitle,
  DialogDescription,
} from 'reka-ui'
import { FileUp, KeyRound, X } from '@lucide/vue'
import { message, tr } from './i18n'
import type { Host } from './workspace'
const props = defineProps<{ groups: string[]; hosts: Host[]; initialGroup?: string }>()
const emit = defineEmits<{ close: []; imported: [count: number] }>()
type Row = {
  name: string
  user: string
  address: string
  port: number
  key: boolean
  key_path?: string | null
}
const busy = ref(false),
  group = ref(props.initialGroup || ''),
  user = ref(''),
  chosen = ref<string[]>([]),
  error = ref('')
const data = ref<{ hosts: Row[]; skipped: number; ignored: number }>()
const duplicate = (name: string) => props.hosts.some((h) => h.name.toLowerCase() === name.toLowerCase())
const profiles = computed(
  () =>
    data.value?.hosts
      .filter((h) => chosen.value.includes(h.name) && !duplicate(h.name))
      .map((h) => ({ ...h, user: h.user || user.value })) ?? [],
)
async function pick() {
  busy.value = true
  error.value = ''
  try {
    const v = await invoke<typeof data.value>('preview_ssh_config')
    if (!v) return
    data.value = v
    chosen.value = v.hosts
      .filter((h) => !duplicate(h.name))
      .slice(0, 500)
      .map((h) => h.name)
  } catch (e) {
    error.value = String(e)
  } finally {
    busy.value = false
  }
}
async function submit() {
  if (busy.value || !profiles.value.length) return
  busy.value = true
  try {
    const n = await invoke<number>('import_profiles', { profiles: profiles.value, group: group.value })
    emit('imported', n)
  } catch (e) {
    error.value = String(e)
  } finally {
    busy.value = false
  }
}
</script>
<template>
  <DialogRoot open @update:open="!$event && !busy && emit('close')">
    <DialogPortal
      ><DialogOverlay class="ks-overlay" />
      <DialogContent class="ks-modal ssh-import">
        <div class="ks-modal-head">
          <DialogTitle>{{ tr('导入 SSH 配置') }}</DialogTitle><button
            type="button"
            class="ico"
            :aria-label="tr('关闭弹窗')"
            :disabled="busy"
            @click="emit('close')"
          >
            <X />
          </button>
        </div>
        <DialogDescription>{{ tr('选择配置文件，勾选要添加的主机。') }}</DialogDescription>
        <form @submit.prevent="submit">
          <fieldset :disabled="busy">
            <button class="ks-btn picker" type="button" @click="pick">
              <FileUp />{{ data ? tr('重新选择') : tr('选择 SSH 配置文件') }}
            </button>
            <template v-if="data">
              <div v-if="data.hosts.length" class="hosts">
                <label
                  v-for="h in data.hosts"
                  :key="h.name"
                  :title="h.key_path || h.address"
                  :class="{ skip: duplicate(h.name) }"
                  ><input
                    type="checkbox"
                    v-model="chosen"
                    :value="h.name"
                    :disabled="duplicate(h.name)"
                  /><span>{{ h.name }}</span
                  ><KeyRound v-if="h.key" :aria-label="tr('私钥')" /><small>{{
                    duplicate(h.name)
                      ? tr('同名主机')
                      : (h.user || user || '…') +
                        '@' +
                        h.address +
                        ':' +
                        h.port +
                        (h.key ? ' · ' + (h.key_path?.split(/[\\/]/).at(-1) || tr('连接时选择私钥')) : '')
                  }}</small></label
                >
              </div>
              <p v-else>{{ tr('未找到可导入的主机') }}</p>
              <small v-if="data.skipped || data.ignored"
                >{{ tr('已跳过 {0} 个主机配置', data.skipped) }} ·
                {{ tr('已忽略 {0} 条配置', data.ignored) }}</small
              >
              <div v-if="data.hosts.length" class="two identity choices">
                <label class="ks-field"
                  >{{ tr('分组')
                  }}<select v-model="group">
                    <option v-for="g in groups" :key="g" :value="g">{{ g || tr('未分组') }}</option>
                  </select></label
                >
                <label v-if="data.hosts.some((h) => !h.user)" class="ks-field"
                  >{{ tr('缺省用户名')
                  }}<input
                    v-model.trim="user"
                    :placeholder="tr('用户名留空的主机将使用此名称')"
                    :required="profiles.some((h) => !h.user)"
                /></label>
              </div>
            </template>
            <p role="alert" v-if="error">{{ message(error) }}</p>
            <p v-if="profiles.length > 500" role="alert">{{ tr('每次最多导入 500 台主机') }}</p>
            <footer>
              <button type="button" class="ks-btn" @click="emit('close')">{{ tr('取消') }}</button>
              <button type="submit" class="ks-btn main" :disabled="!profiles.length || profiles.length > 500">
                {{ tr('导入 {0} 台主机', profiles.length) }}
              </button>
            </footer>
          </fieldset>
        </form>
      </DialogContent></DialogPortal
    ></DialogRoot
  >
</template>
<style scoped>
.ssh-import {
  width: min(550px, 94vw);
}
.hosts {
  max-height: 38vh;
  overflow: auto;
  margin: 12px 0;
}
.hosts label {
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 7px 4px;
  border-bottom: 1px solid var(--line);
}
.hosts label:hover {
  background: var(--wash);
}
.hosts span,
small {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.hosts span {
  max-width: 44%;
}
small,
.skip {
  color: var(--sub);
  font-size: var(--caption);
}
.hosts small {
  margin-left: auto;
}
.picker {
  background: var(--wash);
}
.choices {
  margin-top: 14px;
}
</style>
