const one = (selector) => document.querySelector(selector)
const all = (selector) => [...document.querySelectorAll(selector)]
const strings = all('[data-en]').map((n) => [n, n.textContent.trim(), n.dataset.en])
const aria = all('[data-label]').map((n) => [n, n.getAttribute('aria-label'), n.dataset.label])
const root = document.documentElement
const titleZh = document.title
const params = new URL(location.href)
const byLanguage = (zh, en) => (english ? en : zh)
let english = params.searchParams.get('lang') === 'en'
const tabs = all('.scenes button')
const modes = all('.modes button')
// Only a choice that exists on this page can select a preview image.
function readChoices(url) {
  const choice = (buttons, key, fallback) => {
    const requested = url.searchParams.get(key)
    return buttons.some((button) => button.dataset[key] === requested) ? requested : fallback
  }
  return [choice(tabs, 'scene', 'workspace'), choice(modes, 'phone', 'files')]
}
let [desk, handset] = readChoices(params)
const movie = one('#movie')
const play = one('.play')
const steps = all('.steps button')
const zoom = one('#zoom')
const large = one('#big')
const menu = one('#menu')
const small = one('#shot')
const phone = one('#phone-screen')
const darkPhone = one('.back img')
// Keep screenshots, the video and its captions in step with this release.
const revision = new URL(document.currentScript.src).search
const fileName = (name, ext = 'png') =>
  'images/' + name + '-' + (english ? 'en' : 'zh') + '.' + ext + revision
const scenes = {
  workspace: [
    ['终端与文件分屏', '在终端切换目录时，文件栏可以自动跟随。需远程 Shell 支持。'],
    [
      'Terminal and SFTP side by side',
      'The file browser can follow directory changes reported by your shell.',
    ],
  ],
  paste: [
    ['确认粘贴上传的目录', '复制本地文件，粘贴到终端，确认目标目录后上传。'],
    ['Confirm a pasted upload', 'Paste a copied file into the terminal and confirm the upload folder.'],
  ],
  files: [
    ['双栏文件管理', '在两个远程目录之间复制或移动文件。'],
    ['Two remote folders', 'Copy or move files between two remote folders.'],
  ],
  editor: [
    ['远程文件查找与替换', '直接编辑远程文本文件，支持查找替换和切换编码。'],
    [
      'Search and replace in a remote file',
      'Edit remote text files, find and replace text, or change the encoding.',
    ],
  ],
  connect: [
    ['选择主机认证方式', '粘贴 SSH 地址，用密码、私钥或 SSH Agent 登录。'],
    ['Host authentication', 'Paste an SSH address and sign in with a password, private key or SSH agent.'],
  ],
  settings: [
    ['终端主题和光标预览', '调整终端配色、字号和行距，当前会话立即生效。'],
    ['Terminal appearance and cursor preview', 'Change colors, font size and line spacing in open sessions.'],
  ],
  mobileSettings: [
    ['手机终端设置', '按输入习惯调整扩展键的顺序。'],
    ['Mobile terminal preferences', 'Reorder the extra keys above the keyboard.'],
  ],
  hosts: [
    ['手机主机列表', '点主机名打开终端，点文件夹图标浏览文件。'],
    ['Mobile host list', 'Tap a host to open a terminal or its folder icon to browse files.'],
  ],
  terminal: [
    ['手机终端与扩展键', '左右滑动键盘上方的按键栏，使用 Esc、Tab 和方向键。'],
    ['Mobile terminal with extra keys', 'Swipe the extra key row for Esc, Tab and arrow keys.'],
  ],
  mobileFiles: [
    ['单栏文件与底部操作区', '长按多选文件，下拉刷新目录。'],
    ['Mobile file list', 'Touch and hold to select files. Pull down to refresh.'],
  ],
  sheet: [
    ['文件操作面板', '点文件可编辑、保存到手机或复制路径。'],
    ['Mobile file actions', 'Tap a file to edit it, save it locally or copy its path.'],
  ],
}
const reduced = matchMedia('(prefers-reduced-motion: reduce)')
function changeArt(node, name, alt, animate) {
  const path = fileName(name)
  if (node.getAttribute('src') !== path) {
    node.src = path
    if (animate && !reduced.matches && node.animate)
      node.animate([{ opacity: 0.42 }, { opacity: 1 }], { duration: 240, easing: 'ease-out' })
  }
  node.alt = alt
}
function showScene(value, animate = true) {
  desk = value
  const [title, description] = scenes[value][Number(english)]
  tabs.forEach((tab) => {
    const active = tab.dataset.scene === desk
    tab.setAttribute('aria-selected', String(active))
    tab.tabIndex = active ? 0 : -1
  })
  one('#preview').setAttribute('aria-labelledby', 'tab-' + desk)
  changeArt(small, desk, title, animate)
  one('#description').textContent = description
}
let nearPhone = params.hash === '#mobile' || params.searchParams.has('phone')
const phoneWatch = new IntersectionObserver(
  ([entry]) => {
    if (!entry.isIntersecting) return
    nearPhone = true
    showPhone(handset, false)
    phoneWatch.disconnect()
  },
  { rootMargin: '320px' },
)
phoneWatch.observe(one('#mobile'))
function showPhone(value, animate = true) {
  handset = value
  const [title, desc] =
    scenes[value === 'files' ? 'mobileFiles' : value === 'settings' ? 'mobileSettings' : value][
      Number(english)
    ]
  modes.forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.phone === value)))
  if (animate || nearPhone) {
    changeArt(phone, 'phone-' + value, title, animate)
    changeArt(darkPhone, value === 'terminal' ? 'phone-files' : 'phone-terminal', '', false)
  }
  one('#phone-detail').textContent = desc
}
function setUpChoices(buttons, key, select, surface, img) {
  const choose = (button) => {
    const value = button.dataset[key]
    select(value)
    const url = new URL(location.href)
    url.searchParams.set(key, value)
    url.hash = key === 'scene' ? 'workspace' : 'mobile'
    history.replaceState(null, '', url)
  }
  const move = (delta) => {
    const index = buttons.findIndex(
      (b) => b.getAttribute('aria-selected') === 'true' || b.getAttribute('aria-pressed') === 'true',
    )
    const t = buttons[(index + delta + buttons.length) % buttons.length]
    choose(t)
    return t
  }
  buttons.forEach((b) => {
    b.addEventListener('click', () => choose(b))
    b.addEventListener('keydown', (e) => {
      const diff = {
        ArrowRight: 1,
        ArrowLeft: -1,
        Home: -buttons.indexOf(b),
        End: buttons.length - 1 - buttons.indexOf(b),
      }[e.key]
      if (diff !== undefined) {
        e.preventDefault()
        move(diff).focus()
      }
    })
  })
  let start = null,
    ignoreUntil = 0
  surface.addEventListener('pointerdown', (e) => {
    if (e.pointerType !== 'mouse' && e.isPrimary) start = { x: e.clientX, y: e.clientY, id: e.pointerId }
  })
  surface.addEventListener('pointerup', (e) => {
    if (!start || e.pointerId !== start.id) return
    const dx = e.clientX - start.x,
      dy = e.clientY - start.y
    start = null
    if (Math.abs(dx) < 44 || Math.abs(dx) < Math.abs(dy) * 1.4) return
    ignoreUntil = performance.now() + 450
    move(dx < 0 ? 1 : -1)
  })
  surface.addEventListener('pointercancel', () => (start = null))
  surface.addEventListener('click', (e) => {
    if (e.detail && performance.now() < ignoreUntil) return
    large.src = img.src
    large.alt = img.alt
    one('#shot-name').textContent = img.alt
    zoom.classList.remove('actual')
    zoom.showModal()
    if (img === small && matchMedia('(max-width:640px)').matches) {
      large
        .decode()
        .then(() => {
          if (zoom.open && !zoom.classList.contains('actual')) resizeImage()
        })
        .catch(() => {})
    }
  })
}
setUpChoices(tabs, 'scene', showScene, one('.window'), small)
setUpChoices(modes, 'phone', showPhone, one('.front'), phone)
function resizeImage() {
  const actual = zoom.classList.toggle('actual')
  const canvas = one('.canvas')
  canvas.scrollLeft = actual ? (canvas.scrollWidth - canvas.clientWidth) / 2 : 0
  canvas.scrollTop = actual ? (canvas.scrollHeight - canvas.clientHeight) / 2 : 0
}
one('.scale').addEventListener('click', resizeImage)
one('.close').addEventListener('click', () => zoom.close())
one('.canvas').addEventListener('click', (e) => {
  if (e.target === large) resizeImage()
  else zoom.close()
})
zoom.addEventListener('close', () => {
  large.removeAttribute('src')
})
function nav(open) {
  menu.setAttribute('aria-expanded', String(open))
  one('#links').classList.toggle('open', open)
}
menu.addEventListener('click', () => nav(menu.getAttribute('aria-expanded') !== 'true'))
document.addEventListener('click', (e) => {
  if (!menu.contains(e.target)) nav(false)
})
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && menu.getAttribute('aria-expanded') === 'true') {
    nav(false)
    menu.focus()
  }
})
matchMedia('(max-width:860px)').addEventListener('change', () => nav(false))
// The upload confirmation is at the bottom of the recording. Keep all player
// controls and captions outside the image. Native controls work without JS.
const cinema = one('.cinema')
const launch = one('.toggle-play')
const seek = one('#scrubber')
const captions = one('#caption')
const goFull = one('.fullscreen')
const trackElement = movie.querySelector('track')
function clock(time) {
  const s = Math.max(0, Math.floor(time))
  return Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0')
}
function renderCaption() {
  const track = trackElement.track
  if (track.mode !== 'hidden') track.mode = 'hidden'
  captions.textContent = Array.from(track.activeCues || [], (cue) => cue.text).join(' ')
}
function syncTime() {
  const len = Number.isFinite(movie.duration) ? movie.duration : 26
  seek.max = String(len)
  seek.value = String(movie.currentTime)
  const time = clock(movie.currentTime) + ' / ' + clock(Math.round(len))
  one('#progress').textContent = time
  seek.setAttribute('aria-valuetext', time)
  selectStep(movie.currentTime)
}
function syncPlayer() {
  launch.setAttribute('aria-label', movie.paused ? byLanguage('播放', 'Play') : byLanguage('暂停', 'Pause'))
  launch.querySelector('use').setAttribute('href', movie.paused ? '#play' : '#pause')
  const expanded = document.fullscreenElement === cinema
  goFull.setAttribute(
    'aria-label',
    expanded ? byLanguage('退出全屏', 'Exit full screen') : byLanguage('全屏', 'Full screen'),
  )
  goFull.querySelector('use').setAttribute('href', expanded ? '#shrink' : '#expand')
  play.hidden = !(movie.ended || (movie.paused && movie.currentTime === 0))
  syncTime()
}
function toggleMovie() {
  if (movie.paused) playDemo(movie.ended ? 0 : undefined)
  else movie.pause()
}
movie.controls = false
movie.tabIndex = 0
movie.setAttribute('aria-describedby', 'caption')
one('.transport').hidden = false
goFull.hidden = !document.fullscreenEnabled || !cinema.requestFullscreen
goFull.addEventListener('click', async () => {
  try {
    if (document.fullscreenElement === cinema) await document.exitFullscreen()
    else await cinema.requestFullscreen()
  } catch {
    goFull.hidden = true
  }
})
document.addEventListener('fullscreenchange', syncPlayer)
launch.addEventListener('click', toggleMovie)
movie.addEventListener('click', toggleMovie)
movie.addEventListener('keydown', (e) => {
  if (e.key === ' ' || e.key === 'Enter') {
    e.preventDefault()
    if (!e.repeat) toggleMovie()
  } else if (['ArrowLeft', 'ArrowRight'].includes(e.key)) {
    e.preventDefault()
    movie.currentTime = Math.max(
      0,
      Math.min(Number(seek.max), movie.currentTime + (e.key === 'ArrowLeft' ? -3 : 3)),
    )
  }
})
seek.addEventListener('input', () => {
  const time = Number(seek.value)
  if (movie.networkState === HTMLMediaElement.NETWORK_EMPTY) movie.load()
  movie.currentTime = time
  play.hidden = true
  selectStep(time)
})
trackElement.track.mode = 'hidden'
trackElement.track.addEventListener('cuechange', renderCaption)
trackElement.addEventListener('load', renderCaption)
for (const event of ['play', 'pause', 'ended', 'loadedmetadata', 'seeked'])
  movie.addEventListener(event, syncPlayer)
function selectStep(second) {
  const current = steps.filter((b) => second >= Number(b.dataset.time)).at(-1) || steps[0]
  steps.forEach((b) => b.setAttribute('aria-pressed', String(b === current)))
}
function playDemo(second) {
  if (second !== undefined) movie.currentTime = second
  play.hidden = true
  movie.play().catch(() => {
    if (movie.paused) play.hidden = false
  })
}
steps.forEach((b) =>
  b.addEventListener('click', () => {
    const time = Number(b.dataset.time)
    selectStep(time)
    playDemo(time)
    const bounds = movie.getBoundingClientRect()
    if (bounds.bottom > innerHeight || bounds.top < 65) movie.scrollIntoView({ block: 'center' })
  }),
)
one('.watch').addEventListener('click', (e) => {
  e.preventDefault()
  if (location.hash !== '#demo') history.pushState(null, '', '#demo')
  movie.scrollIntoView({ block: 'center' })
  movie.focus({ preventScroll: true })
  playDemo(0)
})
play.addEventListener('click', () => {
  playDemo(movie.ended ? 0 : undefined)
  movie.focus({ preventScroll: true })
})
movie.addEventListener('timeupdate', syncTime)
document.addEventListener('visibilitychange', () => {
  if (document.hidden) movie.pause()
})
const sceneWatch = new IntersectionObserver((entries) => {
  if (!entries[0].isIntersecting && !movie.paused) movie.pause()
})
sceneWatch.observe(movie)
// The demo is below the initial viewport. Do not fetch both languages' posters.
let nearDemo = false
const posterWatch = new IntersectionObserver(
  ([entry]) => {
    if (!entry.isIntersecting) return
    nearDemo = true
    movie.poster = fileName('paste')
    posterWatch.disconnect()
  },
  { rootMargin: '230px' },
)
posterWatch.observe(movie)

const platforms = all('button[data-os]')
const download = one('#get-app')
const windowsLink = one('#get-windows .primary').href
const release = one('#release-links a')
const windowsVersion = release.textContent
const releaseRoot = 'https://github.com/jihanuo/EaseShell/releases/'
// Only a hint for the chooser. Never guess a Mac's CPU or start a download.
function suggestedPlatform(url) {
  const explicit = url.searchParams.get('os')
  if (platforms.some((b) => b.dataset.os === explicit)) return explicit
  const ua = navigator.userAgent
  if (/Android/i.test(ua)) return 'android'
  if (/iPhone|iPad|iPod|CrOS/i.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1)) return ''
  if (/Windows/i.test(ua)) return 'windows'
  if (/Macintosh|Mac OS X/i.test(ua)) return 'macos'
  if (/Linux/i.test(ua)) return 'linux'
  return ''
}
let platform = suggestedPlatform(params)
function showDownloads() {
  const current = platform || 'windows'
  for (const button of platforms) {
    const selected = current === button.dataset.os
    button.setAttribute('aria-pressed', String(selected))
    document.getElementById(button.getAttribute('aria-controls')).hidden = !selected
  }
  one('.platforms').hidden = false
  const version = current === 'windows' ? windowsVersion : windowsVersion + '-platform.1'
  release.textContent = version
  release.href = releaseRoot + 'tag/' + version
  one('#release-links a:nth-of-type(2)').href = releaseRoot + 'download/' + version + '/SHA256SUMS.txt'
  const win = platform === 'windows'
  const [label, info] = {
    windows: [
      byLanguage('下载 Windows 安装版', 'Windows setup'),
      byLanguage('x64 · 4.15 MB · 未签名预览版', 'x64 · 4.15 MB · Unsigned preview'),
    ],
    macos: [
      byLanguage('选择 macOS 版本', 'Choose macOS build'),
      byLanguage('Apple Silicon / Intel · 测试版', 'Apple Silicon / Intel · Test build'),
    ],
    linux: [
      byLanguage('下载 Linux 版', 'Get Linux build'),
      byLanguage('Ubuntu 24.04 x64 · 测试版', 'Ubuntu 24.04 x64 · Test build'),
    ],
    android: [
      byLanguage('获取 Android 测试版', 'Get Android build'),
      byLanguage('ARM64 · 调试版', 'ARM64 · Debug APK'),
    ],
    '': [byLanguage('选择下载版本', 'Choose a download'), 'Windows · macOS · Linux · Android'],
  }[platform]
  download.href = win ? windowsLink : '#start'
  download.querySelector('span').textContent = label
  download.querySelector('use').setAttribute('href', win ? '#windows' : '#down')
  one('#platform-info').textContent = info
  one('.hero .portable').hidden = !win
}
platforms.forEach((button) =>
  button.addEventListener('click', () => {
    platform = button.dataset.os
    const url = new URL(location.href)
    url.searchParams.set('os', platform)
    url.hash = 'start'
    history.replaceState(null, '', url)
    showDownloads()
  }),
)
function localize() {
  root.lang = english ? 'en' : 'zh-CN'
  document.title = english ? 'EaseShell · A lightweight SSH terminal and SFTP file manager' : titleZh
  strings.forEach(([el, zh, en]) => (el.textContent = byLanguage(zh, en)))
  aria.forEach(([el, zh, en]) => el.setAttribute('aria-label', byLanguage(zh, en)))
  one('#language').setAttribute('aria-label', byLanguage('Switch to English', '切换到中文'))
  one('#language span').textContent = byLanguage('EN', '中文')
  showDownloads()
  one('#docs').href =
    'https://github.com/jihanuo/EaseShell/blob/main/' + byLanguage('README.zh-CN.md', 'README.md')
  showScene(desk, false)
  showPhone(handset, false)
  const url = fileName('walkthrough', 'webm')
  one('#clip-link').href = url
  if (movie.getAttribute('src') !== url) {
    movie.pause()
    if (nearDemo) movie.poster = fileName('paste')
    const track = trackElement
    captions.textContent = ''
    track.track.mode = 'disabled'
    track.src = fileName('walkthrough', 'vtt')
    track.srclang = byLanguage('zh', 'en')
    track.label = byLanguage('简体中文', 'English')
    movie.src = url
    track.track.mode = 'hidden'
    selectStep(0)
    play.hidden = false
  }
  syncPlayer()
}
one('#language').addEventListener('click', () => {
  english = !english
  const url = new URL(location.href)
  if (english) url.searchParams.set('lang', 'en')
  else url.searchParams.delete('lang')
  history.replaceState(null, '', url)
  localize()
})
addEventListener('popstate', () => {
  const url = new URL(location.href)
  const wantEnglish = url.searchParams.get('lang') === 'en'
  const [scene, phoneView] = readChoices(url)
  const os = suggestedPlatform(url)
  if (english !== wantEnglish || desk !== scene || handset !== phoneView || os !== platform) {
    platform = os
    english = wantEnglish
    desk = scene
    handset = phoneView
    localize()
  }
})
localize()

// Two gently converging fields of file-transfer paths, drawn once with no animation loop.
const rays = one('#rays')
for (let i = 0; i < 17; i++) {
  const arc = document.createElementNS('http://www.w3.org/2000/svg', 'path')
  arc.setAttribute(
    'd',
    'M-10 ' +
      (272 + 15 * i) +
      ' C 285 ' +
      (561 + 8 * i) +
      ' 478 ' +
      (283 + 19 * i) +
      ' 843 ' +
      (563 + 9 * i) +
      ' S 1330 ' +
      (184 + 20 * i) +
      ' 1610 ' +
      (240 + 9 * i),
  )
  arc.setAttribute('stroke', i % 4 === 0 ? '#acdcff' : '#b6b4ff')
  arc.setAttribute('stroke-width', i === 9 ? '1.15' : '.85')
  arc.setAttribute('opacity', String(0.055 + 0.1 * Math.sin((i * Math.PI) / 16)))
  rays.append(arc)
}
