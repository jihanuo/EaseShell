<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { ArrowUpRight, RefreshCw } from '@lucide/vue'
import { invoke } from '@tauri-apps/api/core'
import { language } from './i18n'
import { version } from '../package.json'
import logo from '../src-tauri/logo.svg?url'
import { check, mode, phase, available, automatic, toggle, openLink } from './updates'
const en = (zh: string, eng: string) => (language.value === 'en' ? eng : zh)
const confirm = ref(false)
function manual() {
  confirm.value = false
  void check()
}
const labels: Record<string, string[]> = {
  checking: ['正在检查…', 'Checking…'],
  installing: ['正在下载并验证签名…', 'Downloading and verifying…'],
  latest: ['已是最新版本', 'Up to date'],
  available: ['发现新版本', 'Update available'],
  busy: ['请先保存文件并断开所有会话，再重试。', 'Save your files and disconnect all sessions first.'],
  error: ['操作未完成，请重试或查看发布记录。', 'Could not complete the operation. Retry or see Releases.'],
}
onMounted(async () => {
  if (!mode.value)
    mode.value =
      (await invoke<string>('release_info', { action: 'mode', expected: '' }).catch(() => 'zip')) || 'zip'
})
</script>
<template>
  <section class="release-panel">
    <div class="release-head">
      <img :src="logo" alt="" />
      <div>
        <strong>EaseShell</strong>
        <p>
          v{{ version }} ·
          {{
            mode === 'installed'
              ? en('Windows 安装版', 'Windows setup')
              : mode === 'zip'
                ? 'Windows ZIP'
                : en('桌面版', 'Desktop')
          }}
          · MIT
        </p>
      </div>
    </div>
    <template v-if="mode !== 'other'">
      <div class="pref-row">
        <span role="status"
          >{{ labels[phase]?.[language === 'en' ? 1 : 0] || en('版本更新', 'Software updates') }}
          {{ available ? 'v' + available : '' }}</span
        >
        <button class="pref-cta" :disabled="['checking', 'installing'].includes(phase)" @click="manual">
          <RefreshCw :size="15" />{{ en('检查更新', 'Check for updates') }}
        </button>
      </div>
      <div v-if="available && phase !== 'installing'" class="pref-row">
        <template v-if="mode === 'installed'"
          ><span>{{
            en(
              '安装会退出应用，请先保存并断开会话。',
              'Installation exits EaseShell. Save and disconnect first.',
            )
          }}</span>
          <button v-if="confirm" @click="confirm = false">{{ en('取消', 'Cancel') }}</button>
          <button class="pref-cta" @click="confirm ? check(false, true) : (confirm = true)">
            {{ confirm ? en('确认安装', 'Confirm install') : en('下载并安装', 'Download and install') }}
          </button></template
        >
        <button v-else @click="openLink('notes')">
          {{ en('前往下载新版 ZIP', 'Download the new ZIP') }} ↗
        </button>
      </div>
      <div class="pref-row">
        <div>
          {{ en('启动时检查更新', 'Check on startup') }}
          <p>
            {{ en('连接 GitHub 查询版本，不自动下载安装。', 'Contacts GitHub to check the version only.') }}
          </p>
        </div>
        <button
          role="switch"
          :aria-label="en('启动时检查更新', 'Check on startup')"
          :aria-checked="automatic"
          class="release-toggle"
          @click="toggle"
        >
          <i />
        </button>
      </div>
    </template>
    <button
      class="pref-row release-link"
      v-for="link in [
        ['notes', '版本记录与下载', 'Releases and downloads'],
        ['repo', 'GitHub 项目', 'GitHub repository'],
        ['issues', '问题反馈', 'Report an issue'],
        ['license', '开源许可', 'License'],
      ]"
      :key="link[0]"
      @click="openLink(link[0])"
    >
      {{ en(link[1], link[2]) }}<ArrowUpRight :size="17" />
    </button>
  </section>
</template>
<style>
.release-panel p {
  margin: 5px 0 0;
  color: var(--sub);
  font-size: var(--small);
}
.release-head {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 18px 0 26px;
}
.release-head strong {
  font-size: 1.4em;
}
.release-head img {
  width: 54px;
}
.release-link {
  width: 100%;
  text-align: left;
}
.release-link:hover {
  color: var(--accent);
}
.release-panel .pref-cta {
  display: inline-flex;
  gap: 7px;
  align-items: center;
  white-space: nowrap;
}
.release-toggle {
  background: var(--edge);
  border-radius: 20px;
  width: 38px;
  height: 22px;
  padding: 3px;
  flex: none;
}
.release-toggle i {
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: white;
  display: block;
}
.release-toggle[aria-checked='true'],
.release-dot {
  background: var(--accent);
}
.release-toggle[aria-checked='true'] i {
  margin-left: auto;
}
.release-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  margin-left: auto;
}
</style>
