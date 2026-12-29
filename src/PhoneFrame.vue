<script setup lang="ts">
import { computed, ref, watch, nextTick } from 'vue'
import {
  ArrowUpDown,
  Check,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  Copy,
  Ellipsis,
  FileUp,
  FolderOpen,
  KeyRound,
  Library,
  Minus,
  Moon,
  PanelsTopLeft,
  Pencil,
  Pin,
  PinOff,
  Plus,
  Power,
  Search,
  Server,
  Settings,
  SquareTerminal,
  Sun,
  Trash2,
  X,
  FolderPlus,
  ArrowDownToLine,
  ArrowUpFromLine,
  Eraser,
  MousePointer2,
  RotateCw,
} from '@lucide/vue'
import PhoneSheet from './PhoneSheet.vue'
import { language, terminalSize, tr, uiSize } from './i18n'
import { temporary } from './exchange'
import { terminalThemes } from './terminalThemes'
import type { Host } from './workspace'
import type { PhonePage, PhoneSession, PhoneTarget, PhoneCommand } from './phone'
import type { TermAction } from './terminalTools'
import logo from '../src-tauri/logo.svg?url'
import './phone.css'

const props = defineProps<{
  hosts: Host[]
  tabs: PhoneSession[]
  current?: PhoneSession
  active: string
  offline: Set<string>
  jobs: number
  quick: boolean
  share: boolean
  busy: boolean
  blocked: boolean
}>()
const page = defineModel<PhonePage>('page', { required: true })
const query = defineModel<string>('query', { required: true })
const mode = defineModel<string>('mode', { required: true })
const theme = defineModel<string>('theme', { required: true })
const emit = defineEmits<{
  command: [event: PhoneTarget]
  choose: [id: string]
  close: [tab: PhoneSession]
  terminal: [action: TermAction]
  dismiss: []
  sheet: [value: boolean]
}>()
const working = computed(() => page.value === 'work' && !!props.current)
const target = ref<Host>()
const sheet = ref<'' | 'host' | 'work' | 'close' | 'sessions' | 'add' | 'themes' | 'disconnect'>('')
const closeTab = ref<PhoneSession>()
const search = ref<HTMLInputElement>()
const base = ref<'hosts' | 'sessions'>('hosts')
const address = (h: Host) => h.user + '@' + h.address + (h.port === 22 ? '' : ':' + h.port)
const live = (h: Host) =>
  !props.offline.has(h.id) && props.tabs.some((t) => t.h.id === h.id && !t.ended && !t.pending)
const list = computed(() => {
  const q = query.value.toLowerCase().trim()
  const entries = props.hosts.filter((h) =>
    [h.name, h.group, h.address, h.user, address(h)].some((value) => value.toLowerCase().includes(q)),
  )
  const groups = new Map<string, Host[]>()
  for (const host of entries.sort(
    (a, b) => Number(!!b.pinned) - Number(!!a.pinned) || (b.lastUsed || 0) - (a.lastUsed || 0),
  )) {
    const key = host.pinned ? tr('已固定') : host.group || tr('我的主机')
    if (!groups.has(key)) groups.set(key, [])
    groups.get(key)!.push(host)
  }
  return Array.from(groups)
})
const navigation = computed(
  () =>
    [
      { id: 'hosts', title: tr('主机'), icon: Server },
      { id: 'sessions', title: tr('会话'), icon: PanelsTopLeft, badge: props.tabs.length },
      { id: 'transfers', title: tr('传输'), icon: ArrowUpDown, badge: props.jobs },
      { id: 'settings', title: tr('设置'), icon: Settings },
    ] as const,
)
const currentTitle = computed(() => props.current?.title || props.current?.h.name || '')
const info = computed(() => props.current && address(props.current.h))
const file = computed(() => props.active.startsWith('f'))
const themeLabel = computed(() => terminalThemes.find((x) => x.id === theme.value)?.name || tr('跟随外观'))
function setScheme(id: string) {
  theme.value = id
  sheet.value = ''
}
function confirmClose(t: PhoneSession) {
  sheet.value = ''
  emit('close', t)
}
function more(h: Host) {
  target.value = h
  sheet.value = 'host'
}
function askClose(t: PhoneSession) {
  closeTab.value = t
  sheet.value = 'close'
}
function run(cmd: PhoneCommand, host?: Host) {
  if (props.busy) return
  sheet.value = ''
  emit('command', { cmd, host })
}
function term(action: TermAction) {
  sheet.value = ''
  nextTick(() => emit('terminal', action))
}
function choose(id: string) {
  sheet.value = ''
  emit('choose', id)
}
function visit(id: PhonePage | 'queue') {
  if (id === 'queue') return run('queue')
  if (id === 'hosts' || id === 'sessions') base.value = id
  page.value = id
  sheet.value = ''
}
function submit() {
  if (list.value.length) return run(props.share ? 'files' : 'connect', list.value[0][1][0])
  if (props.quick) run('quick')
}
function back() {
  if (sheet.value) {
    sheet.value = ''
    return true
  }
  if (working.value) {
    page.value = base.value
    return true
  }
  if (query.value && page.value === 'hosts') {
    query.value = ''
    return true
  }
  if (page.value !== 'hosts') {
    visit('hosts')
    return true
  }
  return false
}
function focusSearch() {
  visit('hosts')
  nextTick(() => search.value?.focus())
}
watch(
  () => props.active,
  () => {
    sheet.value = ''
  },
)
watch(page, () => {
  sheet.value = ''
})
watch(sheet, (v) => emit('sheet', !!v), { flush: 'sync' })
defineExpose({ back, focusSearch })
</script>
<template>
  <header v-if="working && current" class="phone-work-head">
    <button class="p-ico" :aria-label="tr('返回列表')" @click="back"><ChevronLeft /></button>
    <button class="phone-origin" :aria-label="tr('切换会话')" @click="sheet = 'sessions'">
      <span
        ><i v-if="current.h.production" class="p-prod">{{ tr('生产') }}</i
        ><b>{{ currentTitle }}</b
        ><ChevronDown
      /></span>
      <small>{{ current.ended || offline.has(current.h.id) ? tr('连接已断开') : info }}</small>
    </button>
    <div class="p-toggle" role="group" :aria-label="tr('视图')">
      <button :aria-pressed="!file" :disabled="busy" @click="file && run('connect', current.h)">
        {{ tr('终端') }}
      </button>
      <button :aria-pressed="file" :disabled="busy" @click="!file && run('files', current.h)">
        {{ tr('文件') }}<i v-if="share" class="p-dot" />
      </button>
    </div>
    <button class="p-ico" :aria-label="tr('会话操作')" @click="sheet = 'work'"><Ellipsis /></button>
  </header>
  <section v-else class="phone-home">
    <header class="phone-mast">
      <span v-if="page === 'hosts'"><img :src="logo" alt="" />EaseShell</span>
      <h1 v-else>{{ page === 'sessions' ? tr('会话') : page === 'transfers' ? tr('传输') : tr('设置') }}</h1>
      <button
        v-if="page === 'hosts' && hosts.length"
        :aria-label="tr('添加主机')"
        class="p-ico p-add"
        @click="sheet = 'add'"
      >
        <Plus />
      </button>
      <button v-if="page === 'sessions'" class="p-link" @click="visit('hosts')">
        <Plus />{{ tr('新连接') }}
      </button>
    </header>
    <section class="phone-scroll" v-if="page === 'hosts'" :aria-label="tr('主机')">
      <form class="p-query" @submit.prevent="submit">
        <Search /><input
          ref="search"
          v-model="query"
          type="text"
          :aria-label="tr('搜索主机')"
          :placeholder="tr('搜索主机或输入 user@host')"
          enterkeyhint="go"
          autocorrect="off"
          autocapitalize="off"
          spellcheck="false"
        />
        <button v-if="query" type="button" class="p-ico" :aria-label="tr('清除搜索')" @click="query = ''">
          <X />
        </button>
      </form>
      <div v-if="share" class="p-offer">
        <FileUp /><span>{{ tr('选择接收文件的主机') }}</span
        ><button class="p-ico" :aria-label="tr('忽略')" @click="emit('dismiss')"><X /></button>
      </div>
      <div v-if="!hosts.length && !query" class="p-empty">
        <div class="p-welcome-icon">
          <Server /><span><Plus /></span>
        </div>
        <h2>{{ tr('连接第一台主机') }}</h2>
        <p>{{ tr('添加 SSH 主机，开始使用终端和文件。') }}</p>
        <button class="p-primary" @click="run('new')"><Plus />{{ tr('添加主机') }}</button>
        <button class="p-link" @click="run('import')"><FileUp />{{ tr('导入 SSH 配置') }}</button>
      </div>
      <section v-for="[group, items] of list" :key="group" class="p-group">
        <h2>
          {{ group }} <small>{{ items.length }}</small>
        </h2>
        <div v-for="h in items" :key="h.id" class="p-row" @contextmenu.prevent="more(h)">
          <button class="p-main" :disabled="busy" @click="run(share ? 'files' : 'connect', h)">
            <span class="p-glyph"><Server /><i v-if="live(h)" class="p-dot" /></span>
            <span
              ><b
                >{{ h.name }}<i class="p-prod" v-if="h.production">{{ tr('生产') }}</i></b
              ><small>{{ address(h) }}</small></span
            >
          </button>
          <button
            class="p-ico"
            :aria-label="tr('打开 {0} 文件', h.name)"
            :disabled="busy"
            @click="run('files', h)"
          >
            <FolderOpen />
          </button>
          <button class="p-ico" :aria-label="tr('{0} 的操作', h.name)" @click="more(h)"><Ellipsis /></button>
        </div>
      </section>
      <button v-if="quick" class="p-link" @click="run('quick')">
        <SquareTerminal />{{ tr('仅连接这一次') }}
      </button>
      <p v-else-if="query && !list.length" class="p-message">{{ tr('没有匹配的主机') }}</p>
    </section>
    <section v-else-if="page === 'sessions'" class="phone-scroll">
      <div v-if="!tabs.length" class="p-empty">
        <PanelsTopLeft />
        <h2>{{ tr('暂无会话') }}</h2>
        <button class="p-primary" @click="visit('hosts')">{{ tr('选择主机') }}</button>
      </div>
      <div v-for="t of tabs" :key="t.id" class="p-row">
        <button class="p-main" @click="choose(t.id)">
          <span class="p-glyph"
            ><component :is="t.id.startsWith('f') ? FolderOpen : SquareTerminal" /><i
              v-if="t.attention"
              class="p-dot"
          /></span>
          <span
            ><b
              >{{ t.title || t.h.name }} <i v-if="t.h.production" class="p-prod">{{ tr('生产') }}</i></b
            >
            <small
              >{{ t.ended || offline.has(t.h.id) ? tr('连接已断开') : address(t.h) }} ·
              {{ t.id.startsWith('f') ? 'SFTP' : 'SSH' }}</small
            ></span
          >
        </button>
        <button class="p-ico" :aria-label="tr('关闭会话')" @click="askClose(t)"><X /></button>
      </div>
    </section>
    <slot v-else-if="page === 'transfers'" name="transfers" />
    <section v-else class="phone-scroll p-settings">
      <div class="p-field">
        <span>{{ tr('外观') }}</span>
        <div class="p-toggle">
          <button :aria-pressed="mode === 'dark'" @click="mode = 'dark'"><Moon />{{ tr('深色') }}</button>
          <button :aria-pressed="mode === 'light'" @click="mode = 'light'"><Sun />{{ tr('浅色') }}</button>
        </div>
      </div>
      <div class="p-field">
        <span>{{ tr('语言') }}</span>
        <div class="p-toggle">
          <button :aria-pressed="language === 'zh-CN'" @click="language = 'zh-CN'">中文</button>
          <button :aria-pressed="language === 'en'" @click="language = 'en'">English</button>
        </div>
      </div>
      <div class="p-field">
        <span>{{ tr('界面字号') }}</span>
        <div>
          <button class="p-ico" :aria-label="tr('减小界面字号')" :disabled="uiSize <= 14" @click="uiSize--">
            <Minus /></button
          ><strong>{{ uiSize }}</strong
          ><button class="p-ico" :aria-label="tr('增大界面字号')" :disabled="uiSize >= 18" @click="uiSize++">
            <Plus />
          </button>
        </div>
      </div>
      <div class="p-field">
        <span>{{ tr('终端字号') }}</span>
        <div>
          <button
            class="p-ico"
            :aria-label="tr('减小终端字号')"
            :disabled="terminalSize <= 12"
            @click="terminalSize--"
          >
            <Minus /></button
          ><strong>{{ terminalSize }}</strong
          ><button
            class="p-ico"
            :aria-label="tr('增大终端字号')"
            :disabled="terminalSize >= 28"
            @click="terminalSize++"
          >
            <Plus />
          </button>
        </div>
      </div>
      <button class="p-field" @click="sheet = 'themes'">
        <span>{{ tr('终端主题') }}</span><small>{{ themeLabel }} <ChevronRight /></small>
      </button>
      <button class="p-field" @click="run('import')">{{ tr('导入 SSH 配置') }}<FileUp /></button>
      <button class="p-field" @click="run('library')">{{ tr('收藏和片段') }}<Library /></button>
    </section>
    <nav class="p-nav" :aria-label="tr('主导航')">
      <button
        v-for="item of navigation"
        :key="item.id"
        :aria-label="item.title"
        :aria-description="'badge' in item && item.badge ? String(item.badge) : undefined"
        :aria-current="item.id === page ? 'page' : undefined"
        @click="visit(item.id)"
      >
        <span
          ><component :is="item.icon" /><small v-if="'badge' in item && item.badge">{{
            item.badge
          }}</small></span
        >{{ item.title }}
      </button>
    </nav>
  </section>
  <PhoneSheet v-if="sheet === 'add'" :title="tr('新连接')" :detail="tr('选择连接方式')" @close="sheet = ''">
    <button @click="run('new')"><Plus />{{ tr('添加主机') }}</button>
    <button @click="run('import')"><FileUp />{{ tr('导入 SSH 配置') }}</button>
    <button @click="run('group')"><FolderPlus />{{ tr('新建分组') }}</button>
  </PhoneSheet>
  <PhoneSheet
    v-else-if="sheet === 'host' && target"
    :title="target.name"
    :detail="address(target)"
    @close="sheet = ''"
  >
    <button @click="run('connect', target)"><SquareTerminal />{{ tr('打开终端') }}</button>
    <button @click="run('files', target)"><FolderOpen />{{ tr('打开文件') }}</button>
    <button @click="run('pin', target)">
      <component :is="target.pinned ? PinOff : Pin" />{{ target.pinned ? tr('取消固定') : tr('固定主机') }}
    </button>
    <button @click="run('edit', target)"><Pencil />{{ tr('编辑主机') }}</button>
    <button @click="run('clone', target)"><Copy />{{ tr('复制主机') }}</button>
    <button @click="run('reset', target)"><KeyRound />{{ tr('重置信任') }}</button>
    <button class="p-danger" @click="run('delete', target)"><Trash2 />{{ tr('删除主机') }}</button>
  </PhoneSheet>
  <PhoneSheet v-else-if="sheet === 'themes'" :title="tr('终端主题')" @close="sheet = ''">
    <button @click="setScheme('auto')">{{ tr('跟随外观') }}<Check v-if="theme === 'auto'" /></button>
    <button v-for="c of terminalThemes" :key="c.id" @click="setScheme(c.id)">
      <span class="theme-chip" :style="{ color: c.colors.foreground, backgroundColor: c.colors.background }"
        >Aa</span
      >{{ c.name }}<Check v-if="theme === c.id" />
    </button>
  </PhoneSheet>
  <PhoneSheet v-else-if="sheet === 'sessions'" :title="tr('切换会话')" @close="sheet = ''">
    <button v-for="t of tabs" :key="t.id" @click="choose(t.id)">
      <component :is="t.id.startsWith('f') ? FolderOpen : SquareTerminal" /><span
        >{{ t.title || t.h.name }} · {{ address(t.h) }}</span
      ><Check v-if="active === t.id" />
    </button>
    <button @click="visit('hosts')"><Plus />{{ tr('新连接') }}</button>
  </PhoneSheet>
  <PhoneSheet
    v-else-if="sheet === 'work' && current"
    :title="currentTitle"
    :detail="info"
    @close="sheet = ''"
  >
    <button v-if="current.ended || offline.has(current.h.id)" @click="run('reconnect', current.h)">
      <RotateCw />{{ tr('重新连接') }}
    </button>
    <template v-else-if="!file">
      <button @click="term('search')"><Search />{{ tr('搜索终端') }}</button>
      <button @click="term('quick')"><MousePointer2 />{{ tr('快速选取') }}</button>
      <button @click="term('upload')"><ArrowUpFromLine />{{ tr('上传文件…') }}</button>
      <button @click="term('download')"><ArrowDownToLine />{{ tr('下载到…') }}</button>
      <button @click="term('clear')"><Eraser />{{ tr('清屏') }}</button>
    </template>
    <button @click="run('queue')">
      <ArrowUpDown />{{ tr('传输任务') }} <span v-if="jobs">{{ jobs }}</span>
    </button>
    <button @click="run('library')"><Library />{{ tr('收藏和片段') }}</button>
    <button @click="run('extra', current.h)"><SquareTerminal />{{ tr('新建终端') }}</button>
    <button @click="run('rename', current.h)"><Pencil />{{ tr('重命名标签') }}</button>
    <button v-if="temporary(current.h)" @click="run('save', current.h)">
      <Plus />{{ tr('保存为主机…') }}
    </button>
    <button @click="askClose(current)"><X />{{ tr('关闭会话') }}</button>
    <button class="p-danger" @click="sheet = 'disconnect'"><Power />{{ tr('断开连接') }}</button>
  </PhoneSheet>
  <PhoneSheet
    v-else-if="sheet === 'disconnect' && current"
    :title="tr('断开此主机的全部会话？')"
    :detail="info"
    @close="sheet = ''"
  >
    <button class="p-danger" @click="run('disconnect', current.h)"><Power />{{ tr('断开连接') }}</button>
    <button @click="sheet = ''">{{ tr('取消') }}</button>
  </PhoneSheet>
  <PhoneSheet
    v-else-if="sheet === 'close' && closeTab"
    :title="tr('关闭会话')"
    :detail="(closeTab.title || closeTab.h.name) + ' · ' + address(closeTab.h)"
    @close="sheet = ''"
  >
    <button class="p-danger" @click="confirmClose(closeTab)"><X />{{ tr('关闭会话') }}</button>
    <button @click="sheet = ''">{{ tr('取消') }}</button>
  </PhoneSheet>
</template>
