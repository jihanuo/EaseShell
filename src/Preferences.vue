<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import {
  ArrowLeft,
  Check,
  ChevronRight,
  CircleAlert,
  FileUp,
  Keyboard,
  Info,
  Library,
  Minus,
  Monitor,
  Moon,
  Plus,
  RotateCcw,
  Search,
  Sun,
  X,
} from '@lucide/vue'
import { version } from '../package.json'
import logo from '../src-tauri/logo.svg?url'
import { tr, language, bilingual, message, terminalSize, uiSize } from './i18n'
import { behavior, dark, fontFamily, saveFailures, terminalTheme } from './settings'
import { refs, settingPages, resetPage, searchSettings, isChanged, shortcuts, type Row } from './settingRows'
import { terminalScheme } from './terminalThemes'
import WindowControls from './WindowControls.vue'
import AboutUpdates from './AboutUpdates.vue'
import { available } from './updates'
import './preferences.css'

const props = defineProps<{ mobile?: boolean; frame?: boolean; exportFiles?: boolean; notice?: string }>()
const emit = defineEmits<{
  close: []
  notifications: []
  retry: []
  notice: [value: unknown]
  command: [action: 'import' | 'library']
}>()
const pages = settingPages(!!props.mobile)
const keyMap = shortcuts(navigator.platform.startsWith('Mac'), !!props.exportFiles)
const active = ref(props.mobile ? '' : 'general')
const confirming = ref(false)
const field = ref<HTMLInputElement>()
const query = ref('')
const body = ref<HTMLElement>()
const search = computed(() => query.value.trim())
const overview = computed(() => props.mobile && !active.value && !search.value)
const page = computed(() => pages.find((p) => p.id === active.value))
const categories = props.mobile
  ? pages
  : [
      ...pages,
      { id: 'keys', title: '快捷键' as const, icon: Keyboard },
      { id: 'about', title: '关于与更新' as const, icon: Info },
    ]
const about = computed(
  () =>
    !props.mobile &&
    (search.value
      ? /更新|版本|关于|反馈|许可|update|about|license|github|version|feedback/i.test(search.value)
      : active.value === 'about'),
)
const title = computed(() =>
  search.value
    ? tr('搜索结果')
    : page.value
      ? tr(page.value.title)
      : active.value === 'keys'
        ? tr('快捷键')
        : active.value === 'about'
          ? tr('关于与更新')
          : tr('设置'),
)
const quick = pages[0].rows.filter((r) => r.key === 'mode' || r.key === 'language')
const results = computed(() => {
  if (search.value) return searchSettings(pages, search.value)
  if (overview.value) return [{ ...pages[0], id: 'quick', rows: quick }]
  return page.value ? [page.value] : []
})
const bindings = computed(() => {
  if (props.mobile || (!search.value && active.value !== 'keys')) return []
  const words = search.value.toLowerCase().split(/\s+/)
  return keyMap.filter(([group, label, keys]) => {
    const terms = [bilingual('快捷键'), bilingual(group), bilingual(label), keys].join(' ').toLowerCase()
    return words.every((w) => terms.includes(w))
  })
})
const colors = computed(() => terminalScheme(terminalTheme.value, dark.value).colors)
const previewStyle = computed(() => ({
  fontFamily: fontFamily.value,
  fontSize: terminalSize.value + 'px',
  lineHeight: behavior.lineHeight / 100,
  color: colors.value.foreground,
  background: colors.value.background,
  '--caret': colors.value.cursor,
}))
function select(id: string) {
  confirming.value = false
  query.value = ''
  active.value = id
}
function clear() {
  query.value = ''
  if (!props.mobile) field.value?.focus()
}
function back() {
  if (confirming.value) confirming.value = false
  else if (query.value) clear()
  else if (props.mobile && active.value) select('')
  else return false
  return true
}
function keys(event: KeyboardEvent) {
  if (event.isComposing) return
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'f') {
    event.preventDefault()
    field.value?.select()
  }
}
watch([active, search], () => {
  confirming.value = false
  body.value?.scrollTo(0, 0)
})
function step(row: Row, delta: number) {
  if (!row.step) return
  const target = refs[row.key]
  target.value = Math.min(row.step.max, Math.max(row.step.min, Number(target.value) + delta))
}
function toggle(row: Row) {
  if (row.key === 'notifications') return emit('notifications')
  refs[row.key].value = !refs[row.key].value
}
function reset() {
  if (page.value) resetPage(page.value)
  confirming.value = false
}
function resetSizes() {
  uiSize.value = 15
  terminalSize.value = 16
}
function showHint(row: Row) {
  return row.hint && (row.key !== 'rightPaste' || behavior.rightPaste)
}
function navKeys(event: KeyboardEvent, index: number) {
  if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return
  event.preventDefault()
  const count = categories.length
  const next =
    event.key === 'Home'
      ? 0
      : event.key === 'End'
        ? count - 1
        : (index + (event.key === 'ArrowDown' ? 1 : -1) + count) % count
  const target = event.currentTarget as HTMLElement
  select(categories[next].id)
  nextTick(() => target.parentElement?.querySelectorAll('button')[next].focus())
}
defineExpose({ back })
</script>
<template>
  <div class="pref-root" :class="mobile ? 'p-settings' : 'pref-desktop'" @keydown="keys">
    <header v-if="!mobile" class="pref-top" data-tauri-drag-region>
      <button
        class="ico"
        :aria-label="tr('关闭设置')"
        :title="tr('关闭设置') + '  Esc'"
        @click="emit('close')"
      >
        <ArrowLeft />
      </button>
      <span data-tauri-drag-region>{{ tr('设置') }}</span>
      <WindowControls v-if="frame" @notice="emit('notice', $event)" />
    </header>
    <div class="pref-rail">
      <header v-if="mobile" class="pref-mobile-title">
        <button v-if="!overview" class="ico" :aria-label="tr('返回设置')" @click="back"><ArrowLeft /></button>
        <h1>{{ title }}</h1>
      </header>
      <label v-show="!mobile || !active || !!query" class="pref-search">
        <Search />
        <input
          ref="field"
          type="text"
          inputmode="search"
          v-model="query"
          :aria-label="tr('搜索设置')"
          :placeholder="tr('搜索设置')"
          autocomplete="off"
          spellcheck="false"
        />
        <button v-if="query" class="ico" :aria-label="tr('清空搜索')" @click.prevent="clear"><X /></button>
      </label>
      <nav v-if="!mobile" class="pref-nav" :aria-label="tr('设置分类')">
        <button
          v-for="(item, i) in categories"
          :key="item.id"
          :aria-current="!search && active === item.id ? 'page' : undefined"
          @click="select(item.id)"
          @keydown="navKeys($event, i)"
        >
          <component :is="item.icon" />{{ tr(item.title) }}
          <span v-if="item.id === 'about' && available" class="release-dot"></span>
        </button>
      </nav>
      <div v-if="!mobile" class="pref-about">
        <img :src="logo" alt="" /><span>EaseShell</span><small>v{{ version }}</small>
      </div>
    </div>
    <div
      ref="body"
      class="pref-content"
      :aria-label="title"
      role="region"
      :key="mobile ? active : 'settings'"
    >
      <div class="pref-inner">
        <div v-if="!mobile" class="pref-title">
          <h1>{{ title }}</h1>
          <button
            v-if="page && !search && !confirming"
            class="pref-reset"
            :disabled="!page.rows.some(isChanged)"
            @click="confirming = true"
          >
            <RotateCcw />{{ tr('恢复本页默认值') }}
          </button>
        </div>
        <div v-if="saveFailures.size" class="pref-warning" role="alert">
          <CircleAlert />{{ tr('设置未保存，请重试')
          }}<button @click="emit('retry')">{{ tr('重试') }}</button>
        </div>
        <div v-if="notice === '系统通知不可用，保留应用内提醒'" class="pref-warning" role="status">
          {{ message(notice) }}
        </div>
        <div v-if="!mobile && confirming" class="pref-confirm">
          <span>{{ tr('只恢复本页的设置，保留主机和文件。') }}</span>
          <button @click="confirming = false">{{ tr('取消') }}</button>
          <button class="pref-cta" @click="reset">{{ tr('恢复默认值') }}</button>
        </div>
        <section v-for="section of results" :key="section.id" class="pref-section">
          <p v-if="section.id === 'connection' && !search" class="pref-sub">{{ tr('下次连接时生效') }}</p>
          <h2 v-if="search"><component :is="section.icon" />{{ tr(section.title) }}</h2>
          <div
            v-if="section.id === 'terminal'"
            class="pref-demo"
            :style="previewStyle"
            role="img"
            :aria-label="tr('终端预览')"
          >
            <div class="pref-swatches" aria-hidden="true">
              <i
                v-for="c of [
                  colors.red,
                  colors.yellow,
                  colors.green,
                  colors.cyan,
                  colors.blue,
                  colors.magenta,
                ]"
                :key="c"
                :style="{ backgroundColor: c }"
              />
            </div>
            <div>
              <span :style="{ color: colors.green }">demo@dev</span>
              <span :style="{ color: colors.blue, marginLeft: '1ch' }">~/app</span>
            </div>
            <div>
              <span :style="{ color: colors.cyan }">$</span> git status
              <span :style="{ color: colors.yellow }">-sb</span>
            </div>
            <div>
              <span :style="{ color: colors.green }">## main</span>
              <span :style="{ color: colors.brightBlack }">...origin/main</span>
            </div>
            <div>
              <span :style="{ color: colors.cyan }">$</span>
              <i class="pref-caret" :class="[behavior.cursor, { blink: behavior.blink }]" />
            </div>
          </div>
          <div
            v-if="section.id === 'editor'"
            class="pref-code"
            :style="{
              fontSize: behavior.editorSize ? behavior.editorSize + 'px' : undefined,
              tabSize: behavior.tabWidth,
              whiteSpace: behavior.wrap ? 'pre-wrap' : 'pre',
            }"
            role="img"
            :aria-label="tr('编辑器预览')"
          >
            <div><em>server</em> {</div>
            <div>{{ '\t' }}<em>listen</em> 8080;</div>
            <div>{{ '\t' }}<em>access_log</em> /var/log/nginx/access.log combined;</div>
            <div>}</div>
          </div>
          <template v-for="row of section.rows" :key="row.key">
            <div
              class="pref-row"
              :data-pref="row.key"
              :class="['pref-' + row.kind, { 'pref-modified': isChanged(row) }]"
            >
              <div class="pref-copy">
                <span :id="'label-' + row.key">{{ tr(row.label) }}</span>
                <small v-if="row.hint && showHint(row)" :id="'help-' + row.key">{{ tr(row.hint) }}</small>
              </div>
              <div
                v-if="row.kind === 'theme' || row.kind === 'segment'"
                :class="row.kind === 'theme' ? 'pref-looks' : 'pref-options'"
                role="group"
                :aria-labelledby="'label-' + row.key"
              >
                <button
                  v-for="item of row.choices"
                  :key="String(item.value)"
                  :lang="row.key === 'language' ? String(item.value) : undefined"
                  :aria-pressed="refs[row.key].value === item.value"
                  @click="refs[row.key].value = item.value"
                >
                  <span
                    v-if="row.kind === 'theme'"
                    class="pref-thumb"
                    :class="String(item.value)"
                    aria-hidden="true"
                  >
                    <span><i /><i /><i /></span>
                    <b><i /><i /><i /></b>
                    <Check v-if="refs[row.key].value === item.value" />
                  </span>
                  <span class="pref-caption"
                    ><component
                      v-if="row.kind === 'theme'"
                      :is="item.value === 'light' ? Sun : item.value === 'dark' ? Moon : Monitor"
                    />{{ item.label ? tr(item.label) : item.text }}</span
                  >
                </button>
              </div>
              <div
                v-else-if="row.step"
                class="pref-stepper"
                role="group"
                :aria-labelledby="'label-' + row.key"
              >
                <button
                  class="ico"
                  :aria-label="tr(row.step.down)"
                  :disabled="Number(refs[row.key].value) <= row.step.min"
                  @click="step(row, -1)"
                >
                  <Minus />
                </button>
                <output>{{ refs[row.key].value }} px</output>
                <button
                  class="ico"
                  :aria-label="tr(row.step.up)"
                  :disabled="Number(refs[row.key].value) >= row.step.max"
                  @click="step(row, 1)"
                >
                  <Plus />
                </button>
              </div>
              <button
                v-else-if="row.kind === 'switch'"
                type="button"
                role="switch"
                :aria-labelledby="'label-' + row.key"
                :aria-describedby="showHint(row) ? 'help-' + row.key : undefined"
                :aria-checked="!!refs[row.key].value"
                @click="toggle(row)"
              >
                <span />
              </button>
              <select
                v-else
                v-model="refs[row.key].value"
                :aria-labelledby="'label-' + row.key"
                :aria-describedby="showHint(row) ? 'help-' + row.key : undefined"
              >
                <option v-for="item of row.choices" :key="String(item.value)" :value="item.value">
                  {{ item.label ? tr(item.label) : item.text }}
                </option>
              </select>
            </div>
            <div
              v-if="
                section.id === 'general' &&
                !search &&
                row.key === 'terminalSize' &&
                (uiSize !== 15 || terminalSize !== 16)
              "
              class="pref-sizes"
            >
              <button class="pref-reset" @click="resetSizes">{{ tr('恢复默认字号') }}</button>
            </div>
          </template>
        </section>
        <template v-if="overview">
          <nav class="pref-phone-list" :aria-label="tr('设置分类')">
            <button v-for="item of pages" :key="item.id" @click="select(item.id)">
              <component :is="item.icon" />{{ tr(item.title) }}<ChevronRight />
            </button>
          </nav>
          <div class="pref-phone-list">
            <button @click="emit('command', 'import')">
              <FileUp />{{ tr('导入 SSH 配置') }}<ChevronRight />
            </button>
            <button @click="emit('command', 'library')">
              <Library />{{ tr('收藏和片段') }}<ChevronRight />
            </button>
          </div>
          <div class="pref-about"><img :src="logo" alt="" />EaseShell v{{ version }}</div>
        </template>
        <template v-else-if="mobile && page && !search">
          <div v-if="confirming" class="pref-confirm">
            <span>{{ tr('只恢复本页的设置，保留主机和文件。') }}</span>
            <button @click="confirming = false">{{ tr('取消') }}</button>
            <button class="pref-cta" @click="reset">{{ tr('恢复默认值') }}</button>
          </div>
          <button v-else class="pref-reset" :disabled="!page.rows.some(isChanged)" @click="confirming = true">
            <RotateCcw />{{ tr('恢复本页默认值') }}
          </button>
        </template>
        <section v-if="bindings.length" class="pref-keys">
          <template v-for="([group, label, keys], i) of bindings" :key="keys + group">
            <h2 v-if="i === 0 || bindings[i - 1][0] !== group">{{ tr(group) }}</h2>
            <div class="pref-row">
              <span>{{ tr(label) }}</span>
              <div>
                <kbd v-for="key of keys.split('+')" :key="key">{{ key }}</kbd>
              </div>
            </div>
          </template>
        </section>
        <AboutUpdates v-if="about" />
        <div v-if="!about && !results.length && !bindings.length" class="pref-empty" role="status">
          <Search />{{ tr('没有匹配的设置') }}<button @click="clear">{{ tr('清空搜索') }}</button>
        </div>
      </div>
    </div>
  </div>
</template>
