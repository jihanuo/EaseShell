import { desktop } from './desktop-fixture.mjs'
import assert from 'node:assert/strict'

function controls(page) {
  const pref = (key) => page.locator('[data-pref="' + key + '"]')
  const nav = (name) =>
    page.locator('.pref-nav,.pref-phone-list').getByRole('button', { name, exact: true }).click()
  const set = (key, label) => pref(key).locator('select').selectOption({ label })
  const flip = (key) => pref(key).getByRole('switch').click()
  const saved = () => page.evaluate(() => window.preferenceWrites.at(-1)?.behavior)
  const overflow = async () => {
    assert.deepEqual(
      await page.evaluate(() =>
        [
          ...document.querySelectorAll(
            '.pref-content,.pref-inner,.pref-row,.pref-rail,.pref-looks,.pref-options,.pref-section,.pref-root,.pref-title,.pref-mobile-title,.pref-nav',
          ),
        ]
          .filter((el) => el.clientWidth && el.scrollWidth > el.clientWidth + 1)
          .map((el) => el.className),
      ),
      [],
    )
  }
  return { pref, nav, set, flip, saved, overflow }
}

await desktop(
  async ({ page, press, click, dialog, term, input, focus, output, btn }) => {
    const { pref, nav, set, flip, saved, overflow } = controls(page)
    await term()
    await output('ready for input\r\n')
    await press('Control+,')
    await page.locator('.pref-root').waitFor()
    assert.equal(await input(), '')
    assert.equal(await page.evaluate(() => window.preferenceWrites.length), 0)
    await click('跟随系统', dialog)
    await page.emulateMedia({ colorScheme: 'dark' })
    await page.waitForFunction(() => document.documentElement.dataset.ease === 'dark')
    await page.emulateMedia({ colorScheme: 'light' })
    await page.waitForFunction(() => document.documentElement.dataset.ease === 'light')
    await click('深色', dialog)
    await click('紧凑', dialog)
    await nav('连接与会话')
    await click('文件', pref('openFiles'))
    await set('defaultAuth', '私钥')
    await set('connectTimeout', '30 s')
    await set('keepAlive', '60 s')
    await set('monitorInterval', '10 s')
    await nav('终端')
    await set('terminalTheme', 'Tokyo Night')
    await set('cursor', '竖线')
    await set('lineHeight', '140%')
    await set('font', '系统等宽字体')
    await set('scrollback', '5,000')
    await set('rightPaste', '粘贴')
    await flip('blink')
    await flip('scrollOnInput')
    await flip('copySelection')
    await click('增大终端字号')
    assert.equal(await page.locator('.pref-caret.bar:not(.blink)').count(), 1)
    assert.equal(await page.locator('.pref-demo').evaluate((el) => getComputedStyle(el).fontSize), '17px')
    await page.setViewportSize({ width: 800, height: 540 })
    await overflow()
    await nav('快捷键')
    assert.ok((await page.locator('.pref-keys .pref-row').count()) >= 28)
    await page.locator('.pref-keys').getByText('Backspace').waitFor()
    await page.locator('.pref-keys').getByText('文件右键菜单').waitFor()
    await overflow()
    await nav('关于与更新')
    await page.getByText(/Windows 安装版/).waitFor()
    await click('检查更新', dialog)
    await page.getByText('已是最新版本').waitFor()
    await page.evaluate(() => (window.nextRelease = '0.2.2'))
    await click('检查更新', dialog)
    await click('下载并安装', dialog)
    assert.equal(await page.evaluate(() => window.updateTarget), undefined)
    await click('确认安装', dialog)
    await page.getByText(/请先保存文件/).waitFor()
    assert.equal(await page.evaluate(() => window.updateTarget), '0.2.2')
    await click('GitHub 项目', dialog)
    assert.equal(await page.evaluate(() => window.releaseLink), 'repo')
    const auto = page.getByRole('switch', { name: '启动时检查更新' })
    assert.equal(await auto.getAttribute('aria-checked'), 'false')
    await auto.click()
    assert.equal(await page.evaluate(() => localStorage.getItem('ease-auto-update')), 'yes')
    await auto.click()
    await overflow()
    if (process.env.EASE_ABOUT_SHOT) await page.screenshot({ path: '.local/about021.png' })
    console.log('Update availability, explicit confirmation, busy protection, opt-in and links passed')
    await press('Control+f')
    const search = page.getByRole('textbox', { name: '搜索设置' })
    assert.ok(await search.evaluate((el) => el === document.activeElement))
    await search.fill('Shift F10')
    await page.locator('.pref-keys').getByText('文件右键菜单').waitFor()
    await search.fill('cursor')
    assert.equal(await pref('cursor').count(), 1)
    await search.fill('不存在的设置')
    await page.getByText('没有匹配的设置').waitFor()
    await press('Escape')
    assert.equal(await search.inputValue(), '')
    await nav('通用')
    await click('English', dialog)
    await searchByText('隐藏')
    assert.equal(await pref('showHidden').count(), 1)
    await press('Escape')
    async function searchByText(value) {
      await page.locator('.pref-search input').fill(value)
    }
    for (let i = 0; i < 3; i++) await click('Increase interface size')
    const desktopOptions = new Set()
    for (const section of [
      'General',
      'Connections',
      'Terminal',
      'Transfers',
      'File manager',
      'Editor',
      'Shortcuts',
    ]) {
      await nav(section)
      for (const k of await page
        .locator('[data-pref]')
        .evaluateAll((rows) => rows.map((el) => el.dataset.pref)))
        desktopOptions.add(k)
      await overflow()
      assert.doesNotMatch(
        (await page.locator('.pref-content').innerText()).replace('简体中文', ''),
        /[\u4e00-\u9fff]/u,
      )
    }
    assert.equal(desktopOptions.size, 33)
    assert.ok(desktopOptions.has('monitorInterval'))
    await nav('Editor')
    await set('editorSize', '21 px')
    await flip('wrap')
    await click('8', pref('tabWidth'))
    await click('Reset this page')
    await press('Escape')
    assert.equal((await saved()).editorSize, 21)
    await click('Reset this page')
    await click('Reset defaults')
    assert.equal((await saved()).editorSize, 0)
    const final = await saved()
    assert.deepEqual([final.defaultAuth, final.connectTimeout, final.keepAlive], ['key', 30, 60])
    assert.equal(final.monitorInterval, 10)
    assert.deepEqual(
      [
        final.openFiles,
        final.font,
        final.lineHeight,
        final.blink,
        final.cursor,
        final.scrollOnInput,
        final.scrollback,
        final.rightPaste,
        final.copySelection,
      ],
      [true, 'mono', 140, false, 'bar', false, 5000, true, true],
    )
    await press('Escape')
    await focus()
    assert.equal(await page.evaluate(() => window.terminalStarts), 1)
    const screen = page.locator('.ks-pty:visible')
    assert.equal(await screen.locator('.xterm-rows').evaluate((el) => getComputedStyle(el).fontSize), '17px')
    assert.equal(await screen.evaluate((el) => getComputedStyle(el).backgroundColor), 'rgb(26, 27, 38)')
    const line = screen.locator('.xterm-rows > div').filter({ hasText: 'ready for input' }).first()
    await line.waitFor()
    const area = await line.boundingBox()
    await page.mouse.move(area.x + 1, area.y + area.height / 2)
    await page.mouse.down()
    await page.mouse.move(area.x + 180, area.y + area.height / 2, { steps: 8 })
    await page.mouse.up()
    await page.waitForFunction(() => window.copiedText?.trim() === 'ready for input')
    await screen.click()
    await page.evaluate(() => window.changeClip({ text: 'echo typed' }))
    await screen.click({ button: 'right' })
    await page.waitForFunction(() => window.terminalInput.join('') === 'echo typed')
    await page.evaluate(() => window.changeClip({ text: 'one\ntwo' }))
    await screen.click({ button: 'right' })
    await dialog.waitFor()
    assert.equal(await input(), 'echo typed')
    await press('Escape')
    await focus()
    await page.keyboard.down('Shift')
    await screen.click({ button: 'right' })
    await page.keyboard.up('Shift')
    await page.getByRole('menu').waitFor()
    assert.equal(await input(), 'echo typed')
    await press('Escape')
    await focus()
    await press('Control+,')
    await nav('General')
    await click('简体中文')
    await click('恢复默认字号')
    await click('关闭设置')
    await focus()
    assert.equal(await page.evaluate(() => window.terminalStarts), 1)
    await click('添加主机')
    await dialog.getByLabel('私钥口令（可留空）').waitFor()
    await click('取消', dialog)
    await focus()
    console.log(
      'Settings, live terminal updates, shortcuts, bilingual search, safe paste, reset, UI sizes and focus passed',
    )
  },
  () => {
    window.fixtureTheme = 'dark'
    window.caps = { pasteRemoteIntoOs: true }
  },
)

await desktop(
  async ({ page, press, click, dialog, row, search }) => {
    const { pref, nav, set, flip, saved } = controls(page)
    await click('设置')
    await nav('文件管理')
    await flip('showHidden')
    await flip('foldersFirst')
    await set('sortBy', '大小')
    await set('utc', 'UTC')
    await set('exactSize', '字节')
    await flip('recentDirs')
    await nav('传输')
    await click('3', pref('parallel'))
    await set('skipExisting', '跳过')
    await flip('confirmUploads')
    await nav('编辑器')
    await set('editorSize', '20 px')
    await click('8', pref('tabWidth'))
    await flip('wrap')
    await flip('matchCase')
    assert.equal(await page.evaluate(() => window.savedLayout.parallel), 3)
    assert.equal((await saved()).confirmUploads, true)
    await click('关闭设置')
    await search.fill('开发')
    await search.press('Enter')
    await click('连接')
    await row('.env').waitFor()
    assert.equal(await page.evaluate(() => window.terminalStarts), 0)
    assert.match(await row('配置文件.txt').innerText(), /UTC/)
    assert.match(await row('配置文件.txt').innerText(), /1,234,567 B/)
    assert.equal(await page.locator('[data-file]').first().getAttribute('data-file'), '配置文件.txt')
    await row('配置文件.txt').dblclick()
    const area = page.getByLabel('文件内容')
    await area.waitFor()
    assert.deepEqual(
      await area.evaluate((el) => {
        const s = getComputedStyle(el)
        return [s.fontSize, s.tabSize, s.whiteSpace, el.wrap]
      }),
      ['20px', '8', 'pre-wrap', 'soft'],
    )
    await press('Control+f')
    assert.equal(
      await dialog.getByRole('button', { name: '区分大小写' }).getAttribute('aria-pressed'),
      'false',
    )
    await press('Escape')
    await press('Escape')
    await dialog.waitFor({ state: 'hidden' })
    await row('配置文件.txt').click()
    await page.evaluate(() =>
      window.changeClip({ files: [{ name: 'abc.txt', size: 3, dir: false, token: 'new' }] }),
    )
    await press('Control+v')
    await dialog.getByText('abc.txt').waitFor()
    assert.equal(await page.evaluate(() => window.historyOfRequests.length), 0)
    await click('取消', dialog)
    await row('配置文件.txt').click()
    await page.evaluate(() =>
      window.changeClip({ files: [{ name: '配置文件.txt', size: 3, dir: false, token: 'same' }] }),
    )
    await press('Control+v')
    await dialog.locator('select').waitFor()
    assert.equal(await dialog.locator('select option:checked').innerText(), '跳过')
    await click('取消', dialog)
    assert.equal(await page.evaluate(() => window.historyOfRequests.length), 0)
    console.log(
      'Saved default opening, file display, sorting, transfer policies, queue and editor behavior passed',
    )
  },
  () => {
    window.fixtureBehavior = { openFiles: true }
    const sample = {
      name: '配置文件.txt',
      size: 1234567,
      dir: false,
      regular: true,
      mode: '-rw-r--r--',
      modified: 1700000000,
    }
    window.fixtureTree = {
      '/home/demo': [
        sample,
        { ...sample, name: '.env', size: 23 },
        { ...sample, name: 'folder', dir: true, regular: false, size: null },
      ],
    }
  },
)
await desktop(async ({ page, click, press, dialog }) => {
  const { pref, nav, set, flip, saved } = controls(page)
  await click('设置')
  await nav('终端')
  await page.evaluate(() => (window.holdPreference = true))
  await flip('blink')
  await page.waitForFunction(() => window.releasePreference)
  await set('cursor', '下划线')
  await set('lineHeight', '160%')
  await flip('blink')
  await page.evaluate(() => {
    window.holdPreference = false
    window.releasePreference()
  })
  await page.waitForFunction(() => window.preferenceWrites.length === 2)
  assert.equal((await saved()).lineHeight, 160)
  assert.equal((await saved()).blink, true)
  await page.evaluate(() => (window.failPreference = true))
  await set('lineHeight', '114%')
  await dialog.getByRole('alert').waitFor()
  await page.evaluate(() => (window.failPreference = false))
  await click('重试', dialog)
  await dialog.getByRole('alert').waitFor({ state: 'hidden' })
  assert.equal((await saved()).lineHeight, 114)
  assert.equal((await saved()).cursor, 'underline')
  await press('Escape')
  console.log('Serialized preferences, rapid edits, visible failure and retry passed')
})

await desktop(
  async ({ page, btn, dialog }) => {
    const { pref, nav, set, overflow } = controls(page)
    const back = () => page.evaluate(() => window.dispatchEvent(new Event('ease-back', { cancelable: true })))
    const tap = (label, container = page) => btn(label, container).tap()
    await tap('设置', page.locator('.p-nav'))
    await page.locator('.p-settings').waitFor()
    await tap('English')
    await nav('General')
    for (let i = 0; i < 3; i++) await tap('Increase interface size')
    await back()
    await nav('Connections')
    assert.equal(await pref('defaultAuth').locator('option').count(), 2)
    await tap('Files', pref('openFiles'))
    await overflow()
    assert.equal(await back(), false)
    const list = page.locator('.pref-phone-list').first()
    await list.waitFor()
    const mobileOptions = new Set()
    for (const section of ['General', 'Connections', 'Terminal', 'Transfers', 'File manager', 'Editor']) {
      await nav(section)
      for (const k of await page
        .locator('[data-pref]')
        .evaluateAll((rows) => rows.map((el) => el.dataset.pref)))
        mobileOptions.add(k)
      assert.equal(
        await page
          .locator(
            '[data-pref=notifications],[data-pref=rightPaste],[data-pref=copySelection],[data-pref=compact],[data-pref=confirmUploads]',
          )
          .count(),
        0,
      )
      if (section === 'Terminal') await set('touchKeys', 'Symbols first')
      for (const [width, height] of [
        [320, 568],
        [390, 844],
        [844, 320],
      ]) {
        await page.setViewportSize({ width, height })
        await overflow()
        assert.deepEqual(
          await page.evaluate(() =>
            [...document.querySelectorAll('.p-settings button,.p-settings select')]
              .filter((el) => el.clientWidth && (el.offsetWidth < 44 || el.offsetHeight < 44))
              .map((el) => el.className || el.textContent),
          ),
          [],
        )
      }
      await page.setViewportSize({ width: 320, height: 568 })
      assert.equal(await back(), false)
      await list.waitFor()
    }
    assert.equal(mobileOptions.size, 27)
    await page.locator('.pref-search input').fill('keyboard')
    await pref('touchKeys').waitFor()
    assert.equal(await back(), false)
    await list.waitFor()
    await tap('Hosts', page.locator('.p-nav'))
    await page.locator('.p-row .p-main').first().tap()
    await tap('Connect', dialog)
    await page.locator('.p-files .p-main').first().waitFor()
    await tap('Terminal', page.locator('.phone-work-head'))
    await page.locator('.touch-strip').waitFor()
    assert.equal(await page.locator('.touch-strip button').nth(1).innerText(), '/')
    console.log(
      'Touch settings navigation, key layout, Back, 44px controls and small-screen translations passed',
    )
  },
  () => {
    Object.defineProperty(navigator, 'platform', { value: 'Linux armv8l' })
    window.fixtureTheme = 'dark'
    window.caps = {
      platform: 'android',
      pasteLocalFiles: false,
      dropLocalFiles: false,
      pasteRemoteIntoOs: false,
    }
  },
  { isMobile: true, hasTouch: true, viewport: { width: 320, height: 568 } },
)

await desktop(
  async ({ page, press, click, dialog, files, row, pane }) => {
    const { nav, flip, pref } = controls(page)
    const toggle = () => flip('notifications')
    await files()
    await press('Control+,')
    await nav('传输')
    await toggle()
    await dialog.getByText('系统通知不可用，保留应用内提醒').waitFor()
    assert.equal(await pref('notifications').getByRole('switch').getAttribute('aria-checked'), 'false')
    await page.evaluate(() => (window.permissionResult = 'granted'))
    await toggle()
    await pref('notifications').locator('[aria-checked=true]').waitFor()
    await press('Escape')
    await row('配置文件.txt').click()
    await click('下载', pane(0))
    await click('下载', dialog)
    await page.waitForFunction(() => !!window.finishJob)
    assert.equal(await page.evaluate(() => window.alerts.length), 0)
    await page.locator('.ks-transfer').click()
    await click('本批完成时提醒我', dialog)
    await click('关闭弹窗', dialog)
    await page.evaluate(() => window.finishJob({ name: '配置文件.txt', count: 1, skipped: false }))
    await page.waitForFunction(() => window.alerts.length > 0)
    assert.deepEqual(await page.evaluate(() => window.alerts.map((n) => [n.title, n.body])), [
      ['EaseShell', '已完成 1'],
    ])
    await page.evaluate(() => window.alerts[0].onclick())
    await dialog.locator('.batch-focus').first().waitFor()
    assert.equal(await page.evaluate(() => window.alerts[0].closed), true)
    await press('Escape')
    await press('Control+,')
    await nav('传输')
    await toggle()
    assert.equal(await pref('notifications').getByRole('switch').getAttribute('aria-checked'), 'false')
    assert.equal(await page.evaluate(() => window.permissionRequests), 2)
    console.log('Notification denial, explicit opt-in, redaction, return to watched batch and opt-out passed')
  },
  () => {
    window.interactiveTransfer = true
    window.permissionResult = 'denied'
    window.permissionRequests = 0
    window.alerts = []
    window.Notification = class {
      static permission = 'default'
      static async requestPermission() {
        window.permissionRequests++
        return (this.permission = window.permissionResult)
      }
      constructor(title, { body }) {
        this.title = title
        this.body = body
        window.alerts.push(this)
      }
      close() {
        this.closed = true
      }
    }
  },
)
