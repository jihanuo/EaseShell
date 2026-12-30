import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import assert from 'node:assert/strict'
const server = await createServer({
  server: { host: '127.0.0.1', port: 0, open: false, watch: null, hmr: false },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: 'msedge' })
  const page = await browser.newPage()
  page.setDefaultTimeout(6500)
  const errors = []
  page.on('pageerror', (e) => errors.push(e.message))
  await page.addInitScript(() => {
    window.fixtureLayout = { folded: true, ratio: 54, parallel: 3 }
  })
  await page.goto(server.resolvedUrls.local[0] + 'tests/files.html', { timeout: 45000 })
  const button = (name) => page.getByRole('button', { name, exact: true }).first()
  const key = (k) => page.keyboard.press(k)
  const channels = () => page.evaluate(() => window.terminalChannels.map((c) => c.input.join('')))
  const display = page.locator('.ks-terminal-pane:visible')
  const query = page.getByRole('combobox', { name: '搜索操作、标签或主机' })
  const command = async (name) => {
    await key('Control+Shift+P')
    await query.fill(name)
    await page.getByRole('option', { name, exact: true }).waitFor()
    await key('Enter')
    await query.waitFor({ state: 'hidden' })
  }
  await page.locator('.ks-app.folded').waitFor({ timeout: 45000 })
  await button('显示主机列表').click()
  await page.waitForFunction(() => window.savedLayout?.folded === false)
  assert.deepEqual(await page.evaluate(() => window.savedLayout), { folded: false, ratio: 54, parallel: 3 })
  await button('命令面板').click()
  await query.fill('不存在')
  assert.equal(await page.getByRole('option').count(), 0)
  await key('Enter')
  assert.ok(await query.isVisible())
  await query.fill('开发机')
  await key('Enter')
  await button('连接').waitFor()
  await key('Control+Shift+P')
  assert.equal(await query.isVisible(), false)
  await button('连接').click()
  await page.locator('.xterm-helper-textarea').waitFor({ state: 'attached' })
  await page.keyboard.type('left')
  await command('并排打开新终端')
  await page.waitForFunction(
    () => window.terminalStarts === 2 && document.activeElement?.closest('.twin-right'),
  )
  assert.equal(await display.count(), 2)
  await page.keyboard.type('right')
  const divider = page.getByRole('separator', { name: '调整分栏宽度' })
  assert.equal(await divider.getAttribute('aria-valuenow'), '54')
  await divider.press('ArrowLeft')
  await page.waitForFunction(() => window.savedLayout.ratio === 52)
  for (const width of [800, 980, 1180, 1440]) {
    await page.setViewportSize({ width, height: 700 })
    const panes = await display.evaluateAll((els) =>
      els.map((el) => {
        const bar = el.querySelector('.ks-address')
        return [el.getBoundingClientRect().x, bar.scrollWidth - bar.clientWidth]
      }),
    )
    assert.ok(panes[0][0] < panes[1][0] && panes.every((x) => x[1] <= 2), JSON.stringify(panes))
  }
  await display.first().locator('.xterm-screen').click()
  await page.keyboard.type('only')
  await key('Control+Tab')
  await page.waitForFunction(() => document.activeElement?.closest('.twin-right'))
  await page.keyboard.type('2')
  await key('Control+Shift+P')
  await query.fill('标签')
  await key('ArrowDown')
  assert.equal(await query.getAttribute('aria-activedescendant'), 'cmd-1')
  await key('Escape')
  await page.waitForFunction(() => document.activeElement?.closest('.twin-right'))
  assert.deepEqual(await channels(), ['leftonly', 'right2'])
  await button('拆分为独立标签').click()
  assert.equal(await display.count(), 1)
  await key('Control+Shift+T')
  await page.waitForFunction(() => window.terminalStarts === 3)
  await key('Control+Shift+PageUp')
  assert.equal(await page.locator('.ks-tab').nth(1).locator('[aria-selected=true]').count(), 1)
  assert.match(await page.locator('.ks-tab.chosen').innerText(), /· 3/)
  await button('并排打开新终端').click()
  await page.waitForFunction(() => window.terminalStarts === 4)
  await page.locator('.ks-tab.chosen .ks-close').click()
  assert.equal(await display.count(), 1)
  assert.equal(await divider.count(), 0)
  await command('终端与文件分屏')
  await page.locator('.ks-file-pane').waitFor()
  assert.equal(await display.count(), 1)
  assert.equal(await page.evaluate(() => window.terminalStarts), 4)
  assert.deepEqual(await channels(), ['leftonly', 'right2', '', ''])
  await command('迁移主机配置')
  await button('导出主机配置').click()
  const exported = await page.evaluate(() => JSON.parse(window.copiedText))
  assert.equal(exported.version, 1)
  assert.equal(exported.profiles[0].name, '开发机')
  assert.equal('keyPath' in exported.profiles[0], false)
  exported.profiles.push({ ...exported.profiles[0], name: 'Imported host', production: true })
  await page.getByLabel('粘贴要导入的主机配置').fill(JSON.stringify(exported))
  await button('导入').click()
  await page.waitForFunction(() => window.imports?.[0]?.production)
  assert.equal(await page.evaluate(() => window.imports.length), 1)
  await page.reload({ timeout: 60000 })
  await button('继续上次工作').click()
  await button('连接').click()
  await page.locator('.ks-file-pane').waitFor()
  assert.deepEqual(errors, [])
  console.log(
    'Command palette, independent terminals, focus, tab switch/reorder, split sizes and saved layout passed',
  )
} finally {
  await browser?.close()
  await server.close()
}
