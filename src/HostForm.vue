<script setup lang="ts">
import { ref, onBeforeUnmount, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { LockKeyhole, KeyRound, FolderOpen, RefreshCw, X, Fingerprint } from '@lucide/vue'
import { tr, message } from './i18n'
import { connectionInput, type Host } from './workspace'
import SecretField from './SecretField.vue'

const props = defineProps<{ groups: string[]; vault: boolean; temporary?: boolean; android?: boolean }>()
const draft = defineModel<Host>({ required: true })
const secret = defineModel<string>('secret', { required: true })
const remember = defineModel<boolean>('remember', { required: true })
const methods = props.android ? (['password', 'key'] as const) : (['password', 'key', 'agent'] as const)
const loading = ref(false)
const error = ref('')
const keys = ref<[string, string][]>(
  draft.value.agentId ? [[draft.value.agentId, draft.value.agentLabel || tr('SSH Agent 密钥')]] : [],
)
let version = 0
onMounted(() => {
  if (!props.android && draft.value.auth === 'agent' && !draft.value.id && !keys.value.length) void refresh()
})
onBeforeUnmount(() => version++)
function clearFile() {
  draft.value.keyPath = null
  secret.value = ''
  remember.value = false
}
function normalize() {
  const out = connectionInput(draft.value.address)
  if (!out) return
  draft.value.address = out.address
  if (out.user) draft.value.user = out.user
  if (out.port) draft.value.port = out.port
}
function pasteAddress(event: ClipboardEvent) {
  const input = event.target as HTMLInputElement
  if (input.selectionStart !== 0 || input.selectionEnd !== input.value.length) return
  const text = event.clipboardData?.getData('text/plain')
  if (!text || !connectionInput(text)) return
  event.preventDefault()
  draft.value.address = text
  normalize()
}
function method(auth: Host['auth']) {
  if (auth === draft.value.auth) return
  version++
  loading.value = false
  error.value = ''
  secret.value = ''
  remember.value = false
  draft.value.auth = auth
  if (auth === 'agent' && !keys.value.length) void refresh()
}
async function browse() {
  const n = ++version
  error.value = ''
  try {
    const path = await invoke<string | null>('choose_key')
    if (n !== version || !path) return
    if (path !== draft.value.keyPath) {
      secret.value = ''
      remember.value = false
    }
    draft.value.keyPath = path
  } catch (e) {
    if (n === version) error.value = String(e)
  }
}
function select(id: string) {
  draft.value.agentId = id
  draft.value.agentLabel = keys.value.find((k) => k[0] === id)?.[1]
}
async function refresh() {
  const n = ++version
  loading.value = true
  error.value = ''
  try {
    const list = await invoke<[string, string][]>('agent_keys')
    if (n !== version) return
    keys.value = list
    if (!list.some((k) => k[0] === draft.value.agentId)) {
      const missing = !!draft.value.agentId
      select(!missing && list.length === 1 ? list[0][0] : '')
      if (missing) error.value = '已选密钥不可用，请重新选择'
    }
  } catch (e) {
    if (n === version) error.value = String(e)
  } finally {
    if (n === version) loading.value = false
  }
}
</script>
<template>
  <div class="host-fields">
    <div class="two">
      <label class="ks-field"
        >{{ tr('主机地址')
        }}<input
          v-model.trim="draft.address"
          :title="tr('支持 user@host:端口 或 ssh -p 端口 user@host')"
          :placeholder="tr('如 user@host:22')"
          required
          autocapitalize="off"
          spellcheck="false"
          @paste="pasteAddress"
          @change="normalize"
      /></label>
      <label class="ks-field"
        >{{ tr('端口') }}<input type="number" min="1" max="65535" v-model.number="draft.port" required
      /></label>
    </div>
    <div class="two identity">
      <label class="ks-field"
        >{{ tr('用户名')
        }}<input
          v-model.trim="draft.user"
          autocomplete="off"
          autocapitalize="off"
          placeholder="root"
          required
      /></label>
      <label class="ks-field"
        >{{ tr('主机别名')
        }}<input v-model.trim="draft.name" maxlength="120" :placeholder="draft.address || tr('按需填写')"
      /></label>
    </div>
    <div class="seg" role="group" :aria-label="tr('认证方式')">
      <button
        v-for="auth in methods"
        :key="auth"
        type="button"
        :aria-pressed="draft.auth === auth"
        @click="method(auth)"
      >
        <component :is="auth === 'password' ? LockKeyhole : auth === 'key' ? KeyRound : Fingerprint" />
        {{ auth === 'password' ? tr('密码') : auth === 'key' ? tr('私钥') : 'SSH Agent' }}
      </button>
    </div>
    <small v-if="draft.auth === 'key' && android">{{ tr('手机端在连接时选择私钥') }}</small>
    <div class="file-row" v-if="draft.auth === 'key' && !temporary && !android">
      <button
        type="button"
        class="choose-file"
        :aria-label="tr('选择私钥文件')"
        :title="draft.keyPath || tr('选择私钥文件')"
        @click="browse"
      >
        <FolderOpen /><span>{{ draft.keyPath?.split(/[\\/]/).at(-1) || tr('在连接时选择') }}</span
        ><b>{{ draft.keyPath ? tr('更换文件') : tr('选择文件') }}</b>
      </button>
      <button type="button" v-if="draft.keyPath" class="ico" :aria-label="tr('移除私钥')" @click="clearFile">
        <X />
      </button>
    </div>
    <div v-if="draft.auth === 'agent'" class="ks-field">
      <label for="agent-key">{{ tr('SSH Agent 密钥') }}</label>
      <div class="file-row">
        <select
          id="agent-key"
          :value="draft.agentId || ''"
          :disabled="loading"
          @change="select(($event.target as HTMLSelectElement).value)"
        >
          <option value="" disabled>{{ loading ? tr('正在获取密钥…') : tr('选择密钥') }}</option>
          <option v-for="[id, label] in keys" :key="id" :value="id">{{ label }}</option>
        </select>
        <button
          type="button"
          class="ico"
          :disabled="loading"
          :aria-label="tr('读取密钥')"
          :title="tr('读取密钥')"
          @click="refresh"
        >
          <RefreshCw />
        </button>
      </div>
    </div>
    <template v-else>
      <SecretField
        :key="draft.auth"
        :private-key="draft.auth === 'key'"
        v-model="secret"
        :placeholder="tr('连接时输入')"
      />
      <label v-if="vault" class="check" :title="tr('保存到系统凭据管理器')"
        ><input type="checkbox" v-model="remember" />{{
          draft.auth === 'key' ? tr('记住口令') : tr('记住密码')
        }}</label
      >
    </template>
    <p role="alert" v-if="error">{{ message(error) }}</p>
    <div class="aux">
      <label v-if="!temporary" class="ks-field"
        >{{ tr('分组')
        }}<select v-model="draft.group">
          <option v-for="g in groups" :key="g" :value="g">{{ g || tr('未分组') }}</option>
        </select></label
      >
      <label class="check"
        ><input type="checkbox" v-model="draft.production" />{{ tr('标记为生产主机') }}</label
      >
    </div>
  </div>
</template>
<style scoped>
.host-fields {
  font-size: var(--small);
}
.seg,
.file-row,
.aux,
.choose-file {
  display: flex;
  align-items: center;
  gap: 8px;
}
.seg {
  background: var(--wash);
  border-radius: 6px;
  padding: 3px;
  margin: 6px 0 14px;
  gap: 3px;
}
.seg button {
  flex: 1;
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 7px;
  height: 33px;
  color: var(--sub);
  border-radius: 4px;
  white-space: nowrap;
}
.seg button[aria-pressed='true'] {
  background: var(--paper);
  color: var(--ink);
  box-shadow: 0 1px 4px #12131822;
  outline: 1px solid var(--line);
}
:root[data-ease='dark'] .seg button[aria-pressed='true'] {
  background: var(--select);
}
.seg button:hover {
  color: var(--ink);
}
.seg svg,
.choose-file svg {
  width: 16px;
  height: 16px;
}
.aux {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: end;
  gap: 22px;
  padding-top: 12px;
  margin-top: 12px;
  border-top: 1px solid var(--line);
}
.aux select {
  margin-bottom: 0;
}
.file-row {
  margin-bottom: 12px;
}
.file-row select {
  margin-bottom: 0;
}
.choose-file {
  text-align: left;
  min-width: 0;
  flex: 1;
  border: 1px solid var(--edge);
  padding: 8px 10px;
  color: var(--sub);
  border-radius: 5px;
}
.choose-file span {
  flex: 1;
  white-space: nowrap;
  text-overflow: ellipsis;
  overflow: hidden;
}
.choose-file b {
  color: var(--accent);
  font-weight: 500;
}
.choose-file:hover {
  background: var(--wash);
}
.check {
  color: var(--sub);
}
@media (max-height: 630px) {
  .aux {
    padding-top: 5px;
    margin-top: 5px;
  }
  .seg {
    margin: 0 0 6px;
  }
  .host-fields input,
  .host-fields select {
    margin-bottom: 5px;
  }
}
@media (max-width: 480px) {
  .seg svg {
    display: none;
  }
  .seg button {
    font-size: var(--caption);
  }
  .aux {
    gap: 8px;
  }
}
</style>
