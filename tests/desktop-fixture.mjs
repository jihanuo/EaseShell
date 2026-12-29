import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import assert from 'node:assert/strict'
export async function desktop(test, init = () => {}, options = {}) {
  const server = await createServer({ server: { host: '127.0.0.1', port: 0, open: false, watch: null } })
  let browser
  try {
    await server.listen()
    browser = await chromium.launch({ channel: 'msedge' })
    const page = await browser.newPage(options)
    const errors = []
    page.setDefaultTimeout(7000)
    page.on('pageerror', (e) => {
      errors.push(e.message)
      console.error(e.message)
    })
    await page.addInitScript(init)
    await page.goto(server.resolvedUrls.local[0] + 'tests/files.html', { timeout: 45000 })
    await page.locator('.ks-app').waitFor({ timeout: 45000 })
    await page.waitForFunction(
      () => document.documentElement.dataset.ease === (window.fixtureTheme || 'light'),
    )
    const press = (key) => page.keyboard.press(key)
    const btn = (name, box = page) => box.getByRole('button', { name, exact: true }).first()
    const click = (name, box) => btn(name, box).click()
    const dialog = page.getByRole('dialog')
    const menu = (name) => page.getByRole('menuitem', { name, exact: true })
    const search = page.getByRole('textbox', { name: '搜索主机' })
    const palette = page.getByRole('combobox', { name: '搜索操作、标签或主机' })
    const command = async (name) => {
      await press('Control+Shift+P')
      await palette.fill(name)
      await page.getByRole('option').first().waitFor()
      await press('Enter')
      await palette.waitFor({ state: 'hidden' })
    }
    const focus = () =>
      page.waitForFunction(() => document.activeElement?.classList.contains('xterm-helper-textarea'))
    const term = async () => {
      await search.fill('开发')
      await search.press('Enter')
      await click('连接')
      await focus()
    }
    const files = async () => {
      await click('打开 开发机 文件')
      await click('连接')
      await page.locator('[data-file="配置文件.txt"]').waitFor()
    }
    const input = () => page.evaluate(() => window.terminalInput.join(''))
    const output = (s, index = 0) => page.evaluate(([s, n]) => window.outputs[n](s), [s, index])
    const row = (name, pane = 0) => page.locator('[data-pane="' + pane + '"] [data-file="' + name + '"]')
    const pane = (n) => page.locator('[data-pane="' + n + '"]')
    const crumb = (name, n = 0) => pane(n).locator('.ks-crumbs').getByText(name, { exact: true })
    try {
      await test({
        page,
        press,
        btn,
        click,
        dialog,
        menu,
        search,
        command,
        palette,
        focus,
        term,
        files,
        input,
        output,
        row,
        pane,
        crumb,
      })
      assert.deepEqual(errors, [])
    } catch (e) {
      console.error((await page.locator('body').innerText()).slice(-500))
      console.error('Focused element', await page.evaluate(() => document.activeElement?.className))
      throw e
    }
  } finally {
    await browser?.close()
    await server.close()
  }
}
