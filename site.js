const $ = (selector) => document.querySelector(selector)
const languages = [...document.querySelectorAll('[data-en]')]
const labels = [...document.querySelectorAll('[data-label]')]
const tabs = [...document.querySelectorAll('[role="tab"]')]
const titleZH = document.title
const lang = $('#language')
const panel = $('#preview')
const shot = $('#shot')
const zoom = $('#zoom')
const video = $('#movie')
const playButton = $('.play')
const captions = {
  workspace: [
    [
      '同一窗口中的 SSH 终端与远程文件',
      '左侧运行命令，右侧查看文件。终端报告当前路径时，文件栏可以自动跟随。',
    ],
    [
      'SSH terminal beside a remote directory',
      'Run commands on the left and browse files on the right. Follow the current directory when the shell reports its path.',
    ],
  ],
  files: [
    ['双栏显示远程工作目录和发布目录', '同时打开两个远端目录，选中文件就能复制或移动到另一栏。'],
    [
      'Two remote folders side by side',
      'Open two remote directories side by side. Copy or move selected items directly to the other pane.',
    ],
  ],
  editor: [
    [
      '远程编辑器中查找与替换版本号',
      '双击打开远程文本。查找替换、选择编码，保存时自动检查远端是否有新改动。',
    ],
    [
      'Find and replace in a remote YAML file',
      'Double-click a remote text file. Search, replace, choose an encoding and check for changes before saving.',
    ],
  ],
  connect: [
    [
      '主机连接中的密码、私钥和 SSH Agent 选项',
      '粘贴用户名、主机和端口，选择密码、私钥或 SSH Agent，也可以预览并导入 OpenSSH 配置。',
    ],
    [
      'Connection settings with password, key file and Agent choices',
      'Paste a user, host and port, then choose password, private key or SSH Agent. You can also preview and import OpenSSH profiles.',
    ],
  ],
}

let english = new URLSearchParams(location.search).get('lang') === 'en'
let active = 0
let generation = 0
let playingBeforeZoom = false
const locale = () => (english ? 'en' : 'zh')
languages.forEach((el) => (el.dataset.zh = el.textContent))
labels.forEach((el) => (el.dataset.zhLabel = el.getAttribute('aria-label')))

function showView(index, keyboard = false) {
  active = (index + tabs.length) % tabs.length
  const selected = tabs[active]
  const key = selected.dataset.view
  const [alt, text] = captions[key][Number(english)]
  tabs.forEach((el, i) => {
    el.setAttribute('aria-selected', String(i === active))
    el.tabIndex = i === active ? 0 : -1
  })
  if (keyboard) selected.focus({ preventScroll: true })
  panel.setAttribute('aria-labelledby', selected.id)
  const url = 'images/' + key + '-' + locale() + '.png'
  const revision = ++generation
  const update = () => {
    if (revision !== generation) return
    shot.alt = alt
    shot.src = url
    $('#description').textContent = text
  }
  if (shot.getAttribute('src') === url) update()
  else {
    const next = new Image()
    next.onload = update
    next.onerror = () => {
      if (revision !== generation) return
      $('#description').textContent = english
        ? 'Preview unavailable. Select a different tab or try again.'
        : '预览暂不可用，请切换标签或重试。'
    }
    next.src = url
  }
}

function languageChanged() {
  document.documentElement.lang = english ? 'en' : 'zh-CN'
  document.title = english ? 'EaseShell — Lightweight SSH terminal and visual SFTP file manager' : titleZH
  languages.forEach((el) => (el.textContent = english ? el.dataset.en : el.dataset.zh))
  labels.forEach((el) => el.setAttribute('aria-label', english ? el.dataset.label : el.dataset.zhLabel))
  lang.setAttribute('aria-label', english ? '切换到中文' : 'Switch to English')
  lang.querySelector('span').textContent = english ? '中文' : 'EN'
  $('#docs').href =
    'https://github.com/jihanuo/EaseShell/blob/main/' + (english ? 'README.md' : 'README.zh-CN.md')
  video.pause()
  video.controls = false
  video.poster = 'images/workspace-' + locale() + '.png'
  const clip = 'images/walkthrough-' + locale() + '.webm'
  $('#clip-link').href = clip
  video.querySelector('source').src = clip
  const track = video.querySelector('track')
  track.srclang = locale()
  track.label = english ? 'English' : '简体中文'
  track.src = 'images/walkthrough-' + locale() + '.vtt'
  track.track.mode = 'showing'
  video.load()
  playButton.hidden = false
  showView(active)
}
lang.addEventListener('click', () => {
  english = !english
  const url = new URL(location.href)
  if (english) url.searchParams.set('lang', 'en')
  else url.searchParams.delete('lang')
  history.replaceState(null, '', url)
  languageChanged()
})
tabs.forEach((tab, i) => {
  tab.addEventListener('click', () => showView(i))
  tab.addEventListener('keydown', (e) => {
    const next = { ArrowLeft: i - 1, ArrowRight: i + 1, Home: 0, End: tabs.length - 1 }[e.key]
    if (next === undefined) return
    e.preventDefault()
    showView(next, true)
  })
})
$('.capture').addEventListener('click', () => {
  playingBeforeZoom = !video.paused
  if (playingBeforeZoom) video.pause()
  $('#big').src = shot.src
  $('#big').alt = shot.alt
  zoom.showModal()
  zoom.scrollLeft = 0
})
zoom.querySelector('button').addEventListener('click', () => zoom.close())
zoom.addEventListener('click', (e) => {
  if (e.target === zoom) zoom.close()
})
zoom.addEventListener('close', () => {
  if (playingBeforeZoom) startDemo()
})
async function startDemo() {
  video.controls = true
  playButton.hidden = true
  try {
    await video.play()
  } catch {
    // Keep the native controls available when playback requires a second gesture.
    video.controls = true
  }
}
video.addEventListener('ended', () => {
  playButton.hidden = false
  video.controls = false
})
video.addEventListener('playing', () => (playButton.hidden = true))
playButton.addEventListener('click', startDemo)
$('.watch').addEventListener('click', (e) => {
  if (e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return
  startDemo()
})
languageChanged()
