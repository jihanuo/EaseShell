import { desktop } from './desktop-fixture.mjs'
import assert from 'node:assert/strict'

await desktop(
  async ({ page, dialog, btn, press, input }) => {
    const tap = async (name, box = page) => btn(name, box).tap()
    const back = () => page.evaluate(() => window.dispatchEvent(new Event('ease-back', { cancelable: true })))
    const rows = page.locator('.p-files .p-main')
    const history = () => page.evaluate(() => window.historyOfRequests)
    const viewport = async (width, height) => {
      await page.setViewportSize({ width, height })
      await page.waitForFunction((h) => document.querySelector('.ks-app').clientHeight === h, height)
      const over = await page.evaluate(() =>
        [
          ...document.querySelectorAll(
            '.phone-home,.phone-files,.phone-work-head,.phone-mast,.p-settings,.phone-choices,.p-nav,.ks-modal',
          ),
        ]
          .filter((n) => n.offsetWidth && n.scrollWidth > n.clientWidth + 1)
          .map((n) => n.className),
      )
      assert.deepEqual(over, [])
    }
    await page.locator('.phone-home').waitFor()
    const search = page.getByRole('textbox', { name: '搜索主机' })
    await search.fill('ssh demo@localhost')
    await page.locator('.p-row .p-main').getByText('开发机').waitFor()
    await search.fill('ssh -p 2200 ops@build.example')
    assert.equal(await page.locator('.p-row .p-main').count(), 0)
    await tap('仅连接这一次')
    assert.equal(await dialog.getByLabel('主机地址').inputValue(), 'build.example')
    assert.equal(await dialog.getByLabel('端口').inputValue(), '2200')
    await tap('取消', dialog)
    await search.clear()
    assert.equal(await page.locator('.ks-tabbar,.ks-brand,.ks-nav,.ks-tools,.ks-quickqueue').count(), 0)
    await tap('打开 开发机 文件')
    await tap('连接', dialog)
    await rows.first().waitFor()
    await tap('上传到此目录…')
    await dialog.getByText('分享 文档.txt').waitFor()
    assert.deepEqual(await history(), [])
    await tap('上传', dialog)
    await page.waitForFunction(() => window.historyOfRequests.length === 1)
    const [request] = await history()
    assert.deepEqual([request.dir, request.name], ['/home/demo', '分享 文档.txt'])
    await page.waitForTimeout(160)
    await rows.first().tap()
    await page.locator('.p-location').getByText('/home/demo/logs').waitFor()
    assert.equal(await back(), false)
    await page.locator('.p-location').getByText('/home/demo').waitFor()
    await rows.last().tap()
    await dialog.getByText('保存到设备…').waitFor()
    assert.equal(await back(), false)
    await dialog.waitFor({ state: 'hidden' })
    await rows.last().tap()
    await tap('保存到设备…', dialog)
    await tap('下载', dialog)
    await page.waitForFunction(() => window.historyOfRequests.length === 2)
    assert.equal((await history())[1].name, '配置文件.txt')
    await tap('终端')
    await page.locator('.touch-strip').waitFor()
    await btn('Ctrl').tap()
    await press('c')
    await tap('Tab')
    await tap('↑')
    await page.waitForFunction(() => window.terminalInput.join('').endsWith('\x03\t\x1b[A'))
    const original = await input()
    for (const [w, h] of [
      [320, 568],
      [375, 390],
      [412, 750],
      [844, 320],
      [640, 216],
      [390, 820],
    ]) {
      await viewport(w, h)
      const keys = await page.locator('.touch-strip').boundingBox()
      const console = await page.locator('.ks-pty').boundingBox()
      assert.ok(keys.y + keys.height <= h + 1 && console.height > 60 && console.width >= w - 8)
    }
    await tap('文件')
    await rows.first().waitFor()
    await tap('返回列表')
    await tap('会话', page.locator('.p-nav'))
    assert.equal(await page.locator('.phone-home .p-row').count(), 2)
    await page.locator('.phone-home .p-main').filter({ hasText: 'SSH' }).tap()
    await page.locator('.touch-strip').waitFor()
    assert.equal(await input(), original)
    assert.equal(await page.evaluate(() => window.terminalChannels.length), 1)
    await tap('切换会话')
    await dialog.locator('button').filter({ hasText: '开发机' }).first().tap()
    await rows.first().waitFor()
    await tap('返回列表')
    await tap('传输', page.locator('.p-nav'))
    await page.locator('.p-transfers').waitFor()
    assert.equal(await page.locator('.p-transfers article').count(), 2)
    assert.equal(await page.getByText('桌面通知').count(), 0)
    await tap('定位远端')
    await rows.first().waitFor()
    await tap('返回列表')
    await tap('设置', page.locator('.p-nav'))
    await tap('English')
    await viewport(320, 620)
    await tap('Hosts', page.locator('.p-nav'))
    await tap('Add host')
    await tap('Add host', dialog)
    await dialog.getByLabel('Host address').waitFor()
    await viewport(320, 440)
    assert.equal(await dialog.getByText('SSH Agent', { exact: true }).count(), 0)
    assert.deepEqual(
      (await history()).map((e) => e.dir),
      ['/home/demo', '/home/demo'],
    )
    console.log(
      'Touch navigation, share selection, download, Back, terminal input, IME viewport, language and live session reuse passed',
    )
  },
  () => {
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
    window.fixtureTheme = 'dark'
    window.shared = true
    window.autoSuccess = true
  },
  { isMobile: true, hasTouch: true, viewport: { width: 390, height: 820 } },
)
