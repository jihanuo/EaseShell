import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import assert from 'node:assert/strict'
const server = await createServer({ server: { host: '127.0.0.1', port: 0, open: false, watch: null } })
let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: 'msedge' })
  const page = await browser.newPage()
  page.setDefaultTimeout(6000)
  const errors = []
  page.on('pageerror', (error) => errors.push(error.message))
  await page.goto(server.resolvedUrls.local[0] + 'tests/files.html', { timeout: 45000 })
  const click = (name) => page.getByRole('button', { name, exact: true }).first().click()
  await page.locator('.ks-app').waitFor({ timeout: 45000 })
  await page.waitForFunction(() => document.documentElement.dataset.ease === 'light')

  await page.evaluate(() => (window.interactiveTransfer = true))
  await click('打开 开发机 文件')
  await click('连接')
  await page.locator('[data-file="配置文件.txt"]').click()
  await click('下载')
  await page.getByRole('dialog').getByRole('button', { name: '下载', exact: true }).click()
  await page.locator('.ks-transfer').click()
  await page.getByLabel('并行主机数').selectOption('1')
  await page.waitForFunction(() => window.progress !== undefined)
  await page.evaluate(() => window.progress.onmessage([100, 400, 'bytes']))
  await click('暂停')
  await page
    .getByText(/已暂停 25%/)
    .first()
    .waitFor()
  assert.deepEqual(await page.evaluate(() => window.control), { token: 'd', action: 'pause' })
  await click('继续')
  await page
    .getByText(/正在校验 25%/)
    .first()
    .waitFor()
  await page.evaluate(() => window.progress.onmessage([0, 0, 'running']))
  await page
    .getByText(/传输中 25%/)
    .first()
    .waitFor()
  await click('暂停')
  await page
    .getByText(/已暂停 25%/)
    .first()
    .waitFor()
  await click('取消传输')
  await page.getByText('已取消', { exact: true }).waitFor()
  assert.deepEqual(await page.evaluate(() => window.control), { token: 'd', action: 'cancel' })
  assert.deepEqual(errors, [])
  console.log('Transfer pause, continue, recheck and cancellation passed')
} finally {
  await browser?.close()
  await server.close()
}
