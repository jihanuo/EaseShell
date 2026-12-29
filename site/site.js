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
    ['终端与文件分屏', '左侧运行命令，右侧浏览文件。终端报告目录时，文件栏可以跟着切换。'],
    [
      'Terminal and SFTP side by side',
      'Run commands on the left and browse files on the right. Follow the current folder when the shell reports it.',
    ],
  ],
  paste: [
    ['确认粘贴上传的目录', '在终端粘贴文件，确认主机和目录后上传。原来写到一半的命令还在。'],
    [
      'Confirm a pasted upload',
      'Paste a file into the terminal and check the destination. Your unfinished command stays on the line.',
    ],
  ],
  files: [
    ['双栏文件管理', '并排打开两个远程目录，选中文件就能跨栏复制或移动。常用的目录组合可以收藏。'],
    [
      'Two remote folders',
      'Compare folders or copy files between panes. Save frequently used pairs for your next session.',
    ],
  ],
  editor: [
    ['远程文件查找与替换', '双击远程文本文件就能改。搜索替换、选择编码，保存前检查远端有没有新变化。'],
    [
      'Search and replace in a remote file',
      'Double-click a text file to edit it. Search, replace and choose an encoding. EaseShell checks for changes before saving.',
    ],
  ],
  connect: [
    ['选择主机认证方式', '粘贴 SSH 地址，选择密码、私钥或 SSH Agent。偶尔用一次的主机，也可以临时连接。'],
    [
      'Host authentication',
      'Paste an SSH address. Use a password, private key or SSH agent. Connect just once without saving a host.',
    ],
  ],
  settings: [
    [
      '终端主题和光标预览',
      '输入“光标”或 cursor 就能找到选项。切换终端配色、字号与行高，已连接的会话会立即更新。',
    ],
    [
      'Terminal appearance and cursor preview',
      'Search settings in English or Chinese. Change the palette, font size or line spacing and see the result in open sessions.',
    ],
  ],
  mobileSettings: [
    ['手机终端设置', '想更快输入路径，可以把斜杠和常用符号放到扩展键盘最前面。'],
    [
      'Mobile terminal preferences',
      'Put the slash and other symbols first on the extra key row to type paths faster.',
    ],
  ],
  hosts: [
    ['手机主机列表', '点主机名进入终端，点旁边的文件夹直接浏览文件。'],
    ['Mobile host list', 'Tap a host for the terminal or the folder icon to go straight to files.'],
  ],
  terminal: [
    ['手机终端与扩展键', '键盘上方保留 Esc、Tab、Ctrl 和方向键。横向滑动可查看更多按键。'],
    [
      'Mobile terminal with extra keys',
      'Esc, Tab, Ctrl and arrows sit above the keyboard. Swipe the key row for more.',
    ],
  ],
  mobileFiles: [
    ['单栏文件与底部操作区', '轻点进入文件夹，长按多选，下拉刷新。'],
    ['Mobile file list', 'Tap to open a folder, hold to select multiple files and pull down to refresh.'],
  ],
  sheet: [
    ['文件操作面板', '轻点文件，从下方选择编辑、保存到设备或复制路径。下滑收起菜单。'],
    [
      'Mobile file actions',
      'Tap a file to edit it, save it to the device or copy its path. Swipe the menu down to close it.',
    ],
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
function showPhone(value, animate = true) {
  handset = value
  const [title, desc] =
    scenes[value === 'files' ? 'mobileFiles' : value === 'settings' ? 'mobileSettings' : value][
      Number(english)
    ]
  modes.forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.phone === value)))
  changeArt(phone, 'phone-' + value, title, animate)
  changeArt(darkPhone, value === 'terminal' ? 'phone-files' : 'phone-terminal', '', false)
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
function localize() {
  root.lang = english ? 'en' : 'zh-CN'
  document.title = english ? 'EaseShell · A lightweight SSH terminal and SFTP file manager' : titleZh
  strings.forEach(([el, zh, en]) => (el.textContent = byLanguage(zh, en)))
  aria.forEach(([el, zh, en]) => el.setAttribute('aria-label', byLanguage(zh, en)))
  one('#language').setAttribute('aria-label', byLanguage('Switch to English', '切换到中文'))
  one('#language span').textContent = byLanguage('EN', '中文')
  one('#docs').href =
    'https://github.com/jihanuo/EaseShell/blob/main/' + byLanguage('README.zh-CN.md', 'README.md')
  showScene(desk, false)
  showPhone(handset, false)
  const url = fileName('walkthrough', 'webm')
  one('#clip-link').href = url
  if (movie.getAttribute('src') !== url) {
    movie.pause()
    movie.poster = fileName('paste')
    const track = trackElement
    captions.textContent = ''
    track.track.mode = 'disabled'
    track.src = fileName('walkthrough', 'vtt')
    track.srclang = byLanguage('zh', 'en')
    track.label = byLanguage('简体中文', 'English')
    movie.src = url
    movie.load()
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
  if (english !== wantEnglish || desk !== scene || handset !== phoneView) {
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
