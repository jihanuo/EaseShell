import { toRefs, type Component } from 'vue'
import {
  SlidersHorizontal,
  Server,
  SquareTerminal,
  FolderOpen,
  ArrowUpDown,
  FilePenLine,
  Keyboard,
} from '@lucide/vue'
import { bilingual, language, terminalSize, tr, uiSize } from './i18n'
import { behavior, compact, defaults, mode, monospaced, parallel, terminalTheme } from './settings'
import { terminalThemes } from './terminalThemes'

type Label = Parameters<typeof tr>[0]
export const refs = {
  ...toRefs(behavior),
  compact,
  mode,
  language,
  uiSize,
  terminalSize,
  terminalTheme,
  parallel,
}
const original = {
  ...defaults,
  compact: false,
  mode: 'dark',
  language: 'zh-CN',
  uiSize: 15,
  terminalSize: 16,
  terminalTheme: 'auto',
  parallel: 2,
} as const
type Key = keyof typeof refs
type Value = (typeof refs)[Key]['value']
type Option = { value: Value; label?: Label; text?: string }
export type Row = {
  key: Key
  label: Label
  hint?: Label
  kind: 'choice' | 'switch' | 'step' | 'theme' | 'segment'
  choices?: Option[]
  step?: { min: number; max: number; up: Label; down: Label }
  aliases?: string
  desktop?: boolean
  phone?: boolean
}
export type Page = { id: string; title: Label; icon: Component; rows: Row[] }
const choice = (value: Value, label: Label): Option => ({ value, label })
const option = (value: Value, text = String(value)): Option => ({ value, text })
const flag = (key: Key, label: Label, hint?: Label): Row => ({ key, label, kind: 'switch', hint })
export function resetPage(page: Page) {
  for (const { key } of page.rows) refs[key].value = original[key]
}
export function isChanged(row: Row) {
  return refs[row.key].value !== original[row.key]
}

function fonts() {
  const items = [choice('auto', '自动选择'), choice('mono', '系统等宽字体')]
  const context = document.createElement('canvas').getContext('2d')
  if (!context) return items
  const width = (family: string) => {
    context.font = '28px ' + family
    return context.measureText('iiii111WWW').width
  }
  // Only offer installed faces. A fixed-width face has the same measurements
  // with either fallback. No platform font enumeration or font downloads.
  for (const [id, name] of Object.entries(monospaced)) {
    if (behavior.font === id || width('"' + name + '", serif') === width('"' + name + '", sans-serif'))
      items.push(option(id, name))
  }
  return items
}
export function settingPages(mobile: boolean): Page[] {
  const pages: Page[] = [
    {
      id: 'general',
      title: '通用',
      icon: SlidersHorizontal,
      rows: [
        {
          key: 'mode',
          label: '界面主题',
          kind: 'theme',
          choices: [choice('dark', '深色'), choice('light', '浅色'), choice('system', '跟随系统')],
          aliases: '外观 appearance color',
        },
        {
          key: 'language',
          label: '界面语言',
          kind: 'segment',
          choices: [option('zh-CN', '简体中文'), option('en', 'English')],
        },
        {
          key: 'uiSize',
          label: '界面字号',
          kind: 'step',
          step: { min: 14, max: 18, down: '减小界面字号', up: '增大界面字号' },
          aliases: '字体',
        },
        {
          key: 'terminalSize',
          label: '终端字号',
          kind: 'step',
          step: { min: 12, max: 28, down: '减小终端字号', up: '增大终端字号' },
          aliases: '字体',
        },
        {
          key: 'compact',
          label: '显示密度',
          kind: 'segment',
          choices: [choice(false, '标准'), choice(true, '紧凑')],
          desktop: true,
        },
      ],
    },
    {
      id: 'connection',
      title: '连接与会话',
      icon: Server,
      rows: [
        {
          key: 'openFiles',
          label: '连接后打开',
          kind: 'segment',
          choices: [choice(false, '终端'), choice(true, '文件')],
          aliases: '默认主机 default sftp ssh',
        },
        {
          key: 'defaultAuth',
          label: '默认认证方式',
          kind: 'choice',
          choices: [
            choice('password', '密码'),
            choice('key', '私钥'),
            ...(mobile ? [] : [option('agent', 'SSH Agent')]),
          ],
          aliases: '登录方式 authentication ssh key 密钥 login',
          hint: '用于新建主机和快速连接，已保存的主机保持原设置。',
        },
        {
          key: 'connectTimeout',
          label: '连接超时',
          kind: 'choice',
          choices: [5, 10, 15, 30, 60].map((n) => option(n, n + ' s')),
          hint: '等待服务器建立 SSH 连接的最长时间。',
          aliases: 'ssh network 网络',
        },
        {
          key: 'keepAlive',
          label: '保活间隔',
          kind: 'choice',
          choices: [choice(0, '不发送'), ...[15, 30, 60, 120].map((n) => option(n, n + ' s'))],
          hint: '连接空闲时定期向服务器发送保活消息。',
          aliases: 'ssh 心跳 heartbeat 断线',
        },
        {
          key: 'monitorInterval',
          label: '主机状态刷新间隔',
          kind: 'choice',
          desktop: true,
          choices: [5, 10, 30].map((n) => option(n, n + ' s')),
          hint: '开启实时更新后生效。',
          aliases: 'monitor metrics CPU 内存 性能 监控',
        },
      ],
    },
    {
      id: 'terminal',
      title: '终端',
      icon: SquareTerminal,
      rows: [
        {
          key: 'terminalTheme',
          label: '终端主题',
          kind: 'choice',
          choices: [choice('auto', '跟随应用'), ...terminalThemes.map((t) => option(t.id, t.name))],
          aliases: '颜色 配色 color theme palette',
        },
        { key: 'font', label: '终端字体', kind: 'choice', choices: fonts(), aliases: '等宽 font monospace' },
        {
          key: 'terminalSize',
          label: '终端字号',
          kind: 'step',
          step: { min: 12, max: 28, down: '减小终端字号', up: '增大终端字号' },
          aliases: '字体',
        },
        {
          key: 'lineHeight',
          label: '行高',
          kind: 'choice',
          choices: [100, 114, 125, 140, 160].map((n) => option(n, n + '%')),
        },
        {
          key: 'cursor',
          label: '光标形状',
          kind: 'choice',
          choices: [choice('block', '方块'), choice('bar', '竖线'), choice('underline', '下划线')],
        },
        flag('blink', '光标闪烁'),
        {
          key: 'scrollback',
          label: '回滚行数',
          kind: 'choice',
          choices: [1000, 5000, 10000, 25000, 50000].map((n) => option(n, n.toLocaleString('en-US'))),
          aliases: '历史 缓冲区 buffer history',
        },
        flag('scrollOnInput', '输入时滚动到底部'),
        {
          key: 'rightPaste',
          label: '右键操作',
          kind: 'choice',
          choices: [choice(false, '显示菜单'), choice(true, '粘贴')],
          hint: '按住 Shift 再单击右键可打开菜单。',
          desktop: true,
          aliases: '鼠标 mouse',
        },
        {
          ...flag('copySelection', '选中即复制', '选中文字后会替换系统剪贴板内容。'),
          desktop: true,
          aliases: '鼠标 剪贴板 mouse clipboard',
        },
        {
          key: 'touchKeys',
          label: '终端扩展键',
          kind: 'choice',
          choices: [
            choice('full', '常用键和符号'),
            choice('basic', '仅常用键'),
            choice('symbols', '符号优先'),
            choice('off', '关闭扩展键'),
          ],
          phone: true,
          aliases: '键盘 keyboard ctrl tab esc',
        },
      ],
    },
    {
      id: 'files',
      title: '文件管理',
      icon: FolderOpen,
      rows: [
        {
          key: 'sortBy',
          label: '默认排序',
          kind: 'choice',
          choices: [choice('name', '名称'), choice('modified', '修改时间'), choice('size', '大小')],
          hint: '打开新文件面板时生效',
        },
        flag('showHidden', '默认显示隐藏文件', '打开新文件面板时生效'),
        flag('foldersFirst', '文件夹排在前面'),
        {
          key: 'exactSize',
          label: '文件大小',
          kind: 'choice',
          choices: [choice(false, '自动换算'), choice(true, '字节')],
        },
        {
          key: 'utc',
          label: '时间显示',
          kind: 'choice',
          choices: [choice(false, '本地时间'), option(true, 'UTC')],
        },
        {
          ...flag('recentDirs', '记录最近目录', '断开连接时清空记录。'),
          desktop: true,
          aliases: '隐私 历史 privacy history',
        },
      ],
    },
    {
      id: 'transfer',
      title: '传输',
      icon: ArrowUpDown,
      rows: [
        {
          key: 'parallel',
          label: '并行主机数',
          kind: 'segment',
          choices: [1, 2, 3].map((n) => option(n)),
          hint: '每台主机同时传一个任务。',
          aliases: '队列 并发 upload download queue',
        },
        {
          key: 'skipExisting',
          label: '同名文件默认处理',
          kind: 'choice',
          choices: [choice(false, '保留两份'), choice(true, '跳过')],
          hint: '确认传输前仍可更改。',
          aliases: '冲突 重名 overwrite duplicate',
        },
        {
          ...flag(
            'confirmUploads',
            '始终确认拖入和粘贴上传',
            '关闭后，普通主机上无冲突的单个文件可直接上传。',
          ),
          desktop: true,
          aliases: '拖拽 剪贴板 clipboard drag',
        },
        { ...flag('notifications', '桌面通知', '接收已订阅的传输和命令提醒。'), desktop: true },
      ],
    },
    {
      id: 'editor',
      title: '编辑器',
      icon: FilePenLine,
      rows: [
        {
          key: 'editorSize',
          label: '编辑器字号',
          kind: 'choice',
          choices: [
            choice(0, '跟随界面'),
            ...Array.from({ length: 17 }, (_, n) => option(n + 12, n + 12 + ' px')),
          ],
          aliases: '字体',
        },
        {
          key: 'tabWidth',
          label: '制表符宽度',
          kind: 'segment',
          choices: [2, 4, 8].map((n) => option(n)),
          aliases: '缩进 tab indent',
        },
        flag('wrap', '自动换行', '长行按窗口宽度折行。'),
        flag('matchCase', '查找时区分大小写'),
      ],
    },
  ]
  for (const page of pages) page.rows = page.rows.filter((row) => !(mobile ? row.desktop : row.phone))
  if (mobile) {
    const terminal = pages.find((p) => p.id === 'terminal')!.rows
    const [keys] = terminal.splice(
      terminal.findIndex((r) => r.key === 'touchKeys'),
      1,
    )
    terminal.splice(1, 0, keys)
  }
  return pages
}
export function searchSettings(pages: Page[], q: string) {
  const seen = new Set<string>()
  const words = q.toLowerCase().split(/\s+/)
  return pages
    .map((page) => ({
      ...page,
      rows: page.rows.filter((row) => {
        if (seen.has(row.key)) return false
        const text = [
          bilingual(page.title),
          bilingual(row.label),
          row.hint && bilingual(row.hint),
          row.key,
          row.aliases,
          ...(row.choices?.map((o) => (o.label ? bilingual(o.label) : o.text)) ?? []),
        ]
          .join(' ')
          .toLowerCase()
        if (!words.every((w) => text.includes(w))) return false
        seen.add(row.key)
        return true
      }),
    }))
    .filter((p) => p.rows.length)
}
export function shortcuts(mac: boolean, exportFiles: boolean) {
  const cmd = mac ? '⌘' : 'Ctrl',
    term = mac ? '⌘' : 'Ctrl+Shift'
  const rows: [Label, Label, string][] = [
    ['工作区', '打开设置', cmd + '+,'],
    ['工作区', '命令面板', cmd + '+Shift+P'],
    ['工作区', '搜索主机', cmd + '+K'],
    ['工作区', '新建终端', cmd + '+Shift+T'],
    ['工作区', '下一标签', 'Ctrl+Tab'],
    ['工作区', '上一标签', 'Ctrl+Shift+Tab'],
    ['终端操作', '复制选区', term + '+C'],
    ['终端操作', '粘贴到终端', term + '+V'],
    ['终端操作', '搜索终端', term + '+F'],
    ['文件操作', '编辑路径', cmd + '+L'],
    ['文件操作', '搜索文件', cmd + '+F'],
    ['文件操作', '打开', mac ? '⌘+↓' : 'Enter'],
    ['文件操作', '上一级', mac ? '⌘+↑' : 'Backspace'],
    ['文件操作', '后退', mac ? '⌥+←' : 'Alt+←'],
    ['文件操作', '前进', mac ? '⌥+→' : 'Alt+→'],
    ['文件操作', '切换选中项', '↑ / ↓'],
    ['文件操作', '扩展选择', 'Shift+↑ / ↓'],
    ['文件操作', '翻页', 'PgUp / PgDn'],
    ['文件操作', '新建文件夹', cmd + '+Shift+N'],
    ['文件操作', '重命名', mac ? 'Return' : 'F2'],
    ['文件操作', '刷新', 'F5'],
    ['文件操作', '文件右键菜单', 'Shift+F10'],
    ['文件操作', '取消选择', 'Esc'],
    ['文件操作', '全选', cmd + '+A'],
    ['文件操作', '复制文件', cmd + '+C'],
    ['文件操作', '粘贴文件上传', cmd + '+V'],
    ['编辑器', '保存文件', cmd + '+S'],
    ['编辑器', '查找和替换', mac ? '⌘+F' : 'Ctrl+H'],
  ]
  if (exportFiles) rows.splice(-2, 0, ['文件操作', '复制到资源管理器', cmd + '+Shift+C'])
  return rows
}
