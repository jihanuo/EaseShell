// Render the application with deterministic, fictional fixtures. No SSH server or local profile is used.
import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import { mkdir } from 'node:fs/promises'
import assert from 'node:assert/strict'
const server = await createServer({
  server: { host: '127.0.0.1', port: 0, open: false, watch: null, hmr: false },
})
await mkdir('site/images', { recursive: true })
let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: 'msedge' })
  for (const locale of ['zh', 'en']) {
    const page = await browser.newPage({
      viewport: { width: 1320, height: 760 },
      deviceScaleFactor: 1.25,
      timezoneId: 'Asia/Shanghai',
    })
    page.setDefaultTimeout(12000)
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    const str = (zh, en) => (locale === 'zh' ? zh : en)
    const setup = ({ locale, mobile }) => {
      const zh = locale === 'zh'
      window.fixtureTheme = 'dark'
      window.fixtureLanguage = zh ? 'zh-CN' : 'en'
      const groups = zh ? ['开发环境', '测试环境', '基础设施'] : ['Development', 'Staging', 'Infrastructure']
      window.fixtureGroups = groups
      const names = [
        ['web-01', 'api-01', 'build-02', 'worker-01'],
        ['staging-web', 'staging-api', 'preview'],
        ['nas-01', 'gpu-lab', 'edge-west'],
      ]
      window.fixtureHosts = names.flatMap((group, i) =>
        group.map((name) => ({
          id: name,
          revision: 1,
          name,
          address: name + '.example',
          user: 'alex',
          port: 22,
          auth: 'password',
          group: groups[i],
          pinned: name === 'web-01',
        })),
      )
      window.fixtureDir = '/srv/atlas'
      const folder = (names) =>
        names.map((file, i) => {
          const dir = typeof file === 'string'
          return {
            name: dir ? file : file[0],
            dir,
            regular: !dir,
            mode: dir ? 'drwxr-xr-x' : '-rw-r--r--',
            modified: Date.parse('2026-12-28T17:36:00+08:00') / 1000 - i * 4505,
            size: dir ? 4096 : file[1],
          }
        })
      window.fixtureTree = {
        '/srv/atlas': folder([
          'assets',
          'config',
          'logs',
          'public',
          'releases',
          'scripts',
          'src',
          ['CHANGELOG.md', 8195],
          ['Dockerfile', 972],
          ['README.md', 3677],
          ['compose.yaml', 1451],
          ['nginx.conf', 2675],
          ['package.json', 2034],
          ['server.js', 6152],
          ['site.webmanifest', 473],
          ['tsconfig.json', 956],
        ]),
        '/srv/atlas/releases': folder([
          'archive',
          'current',
          'previous',
          ['atlas-v2.4.0.zip', 32566421],
          ['atlas-v2.4.1.zip', 34758712],
          ['atlas-v2.5.0.zip', 34403522],
          ['checksums.txt', 345],
          ['deploy.log', 8874],
          ['notes.md', 1783],
          ['release.json', 2382],
          ['rollback.sh', 350],
        ]),
      }
      window.remote = {
        encoding: 'UTF-8',
        eol: 'LF',
        revision: '1',
        text: [
          '# Atlas · Web service',
          'name: atlas',
          '',
          'services:',
          '  web:',
          '    image: atlas-web:2.5.0',
          '    restart: unless-stopped',
          '    ports:',
          '      - "127.0.0.1:8080:80"',
          '    volumes:',
          '      - ./public:/srv/atlas/public:ro',
          '      - ./config:/etc/atlas:ro',
          '    environment:',
          '      LOG_LEVEL: info',
          '      APP_ENV: staging',
          '',
          '  worker:',
          '    image: atlas-worker:2.5.0',
          '    restart: unless-stopped',
          '    depends_on:',
          '      - web',
          '',
        ].join('\n'),
      }
      window.stored = !mobile
      window.caps = { pasteRemoteIntoOs: true }
      if (mobile) {
        Object.defineProperty(navigator, 'platform', { value: 'Linux armv8l' })
        window.caps = {
          platform: 'android',
          pasteLocalFiles: false,
          dropLocalFiles: false,
          copyDownloadedFiles: false,
          copyRemoteWithinSession: false,
          dragRemoteToOs: false,
          pasteRemoteIntoOs: false,
        }
        window.fixtureTree['/srv/atlas'] = window.fixtureTree['/srv/atlas'].filter(
          (x) =>
            !['scripts', 'src', 'CHANGELOG.md', 'nginx.conf', 'site.webmanifest', 'tsconfig.json'].includes(
              x.name,
            ),
        )
      }
    }
    await page.addInitScript(setup, { locale })
    const click = (zh, en) =>
      page
        .getByRole('button', { name: str(zh, en), exact: true })
        .first()
        .click()
    const shot = async (name) => {
      await page.mouse.move(810, 21)
      await page.evaluate(() => document.fonts.ready)
      await page.waitForTimeout(450)
      await page.screenshot({
        path: 'site/images/' + name + '-' + locale + '.png',
        animations: 'disabled',
        caret: 'hide',
      })
    }
    const host = async (name) => page.locator('.ks-name').filter({ hasText: name }).first().dblclick()
    await page.goto(server.resolvedUrls.local[0] + 'tests/files.html', { timeout: 45000 })
    await page.locator('.ks-server').first().waitFor({ timeout: 45000 })
    await host('api-01')
    await page.waitForFunction(() => window.terminalStarts === 1)
    await host('web-01')
    await page.waitForFunction(() => window.terminalStarts === 2)
    await click('终端与文件分屏', 'Split terminal and files')
    await page.locator('[data-file="compose.yaml"]').click()
    const c = (n, t) => '\x1b[38;2;' + n + 'm' + t + '\x1b[0m'
    const blue = (t) => c('133;184;255', t),
      mint = (t) => c('113;218;176', t),
      pink = (t) => c('206;168;248', t),
      gray = (t) => c('147;157;174', t)
    const prompt = mint('alex@web-01') + ' ' + blue('/srv/atlas') + pink('  main') + ' ' + mint('❯') + ' '
    const lines = [
      prompt + 'git status -sb',
      '## ' + mint('main') + '...' + pink('origin/main'),
      '',
      prompt + 'docker compose ps',
      gray('NAME           SERVICE   STATUS        PORTS'),
      'atlas-web-1    web       ' + mint('Up 2 hours') + '    8080->80/tcp',
      'atlas-job-1    worker    ' + mint('Up 2 hours'),
      '',
      prompt + 'ls -1 releases/',
      blue('archive/'),
      blue('current/'),
      blue('previous/'),
      'atlas-v2.5.0.zip',
      'checksums.txt',
      'deploy.log',
      'notes.md',
      'release.json',
      mint('rollback.sh'),
      '',
      prompt + 'tail -3 logs/web.log',
      gray('17:35:57') + '  ' + mint('200') + '  GET  /health        2 ms',
      gray('17:35:59') + '  ' + mint('200') + '  GET  /api/status    7 ms',
      gray('17:36:02') + '  ' + blue('304') + '  GET  /assets/app.js 1 ms',
      '',
      prompt,
    ]
    await page.evaluate((text) => {
      window.outputs[1](text)
      window.reporters[1]('file://web-01.example/srv/atlas')
    }, lines.join('\r\n'))
    await click('跟随终端目录', 'Follow terminal directory')
    await shot('workspace')
    await page.evaluate(() => {
      window.changeClip({
        files: [{ token: 'sample', name: 'atlas-v2.5.1.zip', size: 34589616, dir: false }],
      })
    })
    await page.locator('.ks-pty:visible .xterm-screen').click()
    await page.keyboard.press('Control+Shift+v')
    await page.locator('.upload-dock').waitFor()
    await page.waitForFunction(() => document.querySelector('.upload-dock input')?.value === '/srv/atlas')
    await shot('paste')
    await page.keyboard.press('Escape')
    await click('退出分屏', 'Exit split view')
    await click('打开文件', 'Open files')
    await click('双栏文件管理', 'Dual file panes')
    await page.locator('[data-pane="1"] [data-file="releases"]').dblclick()
    await page.locator('[data-pane="1"] [data-file="atlas-v2.5.0.zip"]').click()
    await shot('files')
    await page.locator('[data-pane="0"] [data-file="compose.yaml"]').dblclick()
    const area = page.getByLabel(str('文件内容', 'File contents'))
    await area.press('Control+h')
    const find = page.getByLabel(str('查找内容', 'Find text'))
    await find.fill('2.5.0')
    await find.press('Enter')
    await page.getByLabel(str('替换为', 'Replace with')).fill('2.5.1')
    await shot('editor')
    await click('关闭编辑器', 'Close editor')
    await click('添加主机', 'Add host')
    const dialog = page.getByRole('dialog')
    await dialog.getByLabel(str('主机地址', 'Host address')).fill('ssh://alex@deploy.example:2222')
    await page.keyboard.press('Tab')
    await dialog.getByLabel(str('主机别名', 'Host name'), { exact: true }).fill('deploy')
    await click('私钥', 'Key file')
    await click('选择私钥文件', 'Choose private key')
    await dialog.getByText('dev_ed25519').waitFor()
    await shot('connect')
    await page.keyboard.press('Escape')
    await dialog.waitFor({ state: 'hidden' })
    await page.keyboard.press('Control+,')
    await page
      .locator('.pref-nav')
      .getByRole('button', { name: str('终端', 'Terminal'), exact: true })
      .click()
    await page.locator('[data-pref=terminalTheme] select').selectOption('tokyo-night')
    await page.locator('[data-pref=cursor] select').selectOption('bar')
    await page.locator('.pref-caret.bar').waitFor()
    await shot('settings')
    assert.deepEqual(errors, [])
    await page.close()
    const phone = await browser.newPage({
      viewport: { width: 390, height: 804 },
      deviceScaleFactor: 2,
      hasTouch: true,
      isMobile: true,
      timezoneId: 'Asia/Shanghai',
    })
    phone.on('pageerror', (e) => errors.push(e.message))
    phone.setDefaultTimeout(11000)
    await phone.addInitScript(setup, { locale, mobile: true })
    const capture = async (name) => {
      await phone.evaluate(() => document.fonts.ready)
      await phone.waitForTimeout(350)
      await phone.screenshot({
        path: 'site/images/phone-' + name + '-' + locale + '.png',
        animations: 'disabled',
        caret: 'hide',
      })
    }
    const tap = (zh, en) =>
      phone
        .getByRole('button', { name: str(zh, en), exact: true })
        .first()
        .tap()
    await phone.goto(server.resolvedUrls.local[0] + 'tests/files.html')
    await phone.locator('.phone-home').waitFor()
    await capture('hosts')
    await tap('设置', 'Settings')
    await phone
      .locator('.pref-phone-list')
      .getByRole('button', { name: str('终端', 'Terminal'), exact: true })
      .tap()
    await phone.locator('[data-pref=touchKeys] select').selectOption('symbols')
    await capture('settings')
    await tap('主机', 'Hosts')
    await tap('打开 web-01 文件', 'Open files for web-01')
    await tap('连接', 'Connect')
    await phone.locator('.phone-files [data-file="compose.yaml"]').waitFor()
    await capture('files')
    await phone.locator('.phone-files [data-file="compose.yaml"] .p-main').tap()
    await phone.locator('.phone-choices').waitFor()
    await capture('sheet')
    await phone.evaluate(() => window.dispatchEvent(new Event('ease-back', { cancelable: true })))
    await tap('终端', 'Terminal')
    await phone.locator('.touch-strip').waitFor()
    await phone.waitForFunction(() => window.terminalStarts === 1)
    const line = mint('web-01') + ' ' + blue('atlas') + ' ' + mint('❯') + ' '
    const phoneText = [
      line + 'git status -sb',
      '## ' + mint('main') + '...' + pink('origin/main'),
      '',
      line + 'ls',
      blue('assets/    config/    logs/'),
      blue('public/    releases/'),
      'README.md   Dockerfile   compose.yaml',
      'package.json  server.js',
      '',
      line + 'docker compose ps',
      gray('NAME           SERVICE   STATUS'),
      'atlas-web-1    web       ' + mint('Up 2 hours'),
      'atlas-job-1    worker    ' + mint('Up 2 hours'),
      '',
      line + 'tail -4 logs/web.log',
      gray('17:35:57') + '  ' + mint('200') + '   GET /health',
      gray('17:35:59') + '  ' + mint('200') + '   GET /api/status',
      gray('17:36:02') + '  ' + blue('304') + '   GET /assets/app.js',
      gray('17:36:04') + '  ' + mint('200') + '   GET /health',
      '',
      line + 'ls releases/',
      blue('archive/   current/   previous/'),
      'atlas-v2.5.0.zip',
      'checksums.txt   deploy.log',
      'notes.md        release.json',
      mint('rollback.sh'),
      '',
      line,
    ]
    await phone.evaluate((text) => window.outputs[0](text), phoneText.join('\r\n'))
    await capture('terminal')
    await phone.close()
    assert.deepEqual(errors, [])
    console.log('Application screenshots saved for', locale)
  }
} finally {
  await browser?.close()
  await server.close()
}
