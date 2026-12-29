import assert from 'node:assert/strict'
import { createServer } from 'vite'
import { chromium } from 'playwright-core'

const server = await createServer({
  server: { host: '127.0.0.1', port: 0, strictPort: false, open: false, watch: null },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: 'msedge', headless: true })
  const page = await browser.newPage()
  page.setDefaultTimeout(7000)
  page.setDefaultNavigationTimeout(45000)
  const errors = []
  page.on('pageerror', (e) => errors.push(e.message))
  await page.goto(server.resolvedUrls.local[0] + 'tests/terminal.html')
  const button = (name) => page.getByRole('button', { name, exact: true })
  await page.waitForFunction(() => document.activeElement?.classList.contains('xterm-helper-textarea'))
  const take = () => page.evaluate(() => window.sent.splice(0).join(''))
  await page.keyboard.type('abc')
  await page.keyboard.press('Control+c')
  await page.keyboard.press('Control+k')
  await page.keyboard.press('Control+v')
  assert.equal(await take(), 'abc\x03\x0b\x16')
  // Chromium composition events, independent of the physical keyboard layout.
  const session = await page.context().newCDPSession(page)
  await session.send('Input.imeSetComposition', { text: 'zhongwen', selectionStart: 8, selectionEnd: 8 })
  await session.send('Input.insertText', { text: '中文' })
  await page.waitForFunction(() => window.sent.length)
  assert.equal(await take(), '中文')
  await page.evaluate(() => window.draw('demo 中文\r\ndemo test\r\n\x1b[?2004h'))
  await page.keyboard.press('Control+Shift+f')
  const search = page.getByLabel('查找终端文本')
  await search.fill('demo')
  await page.getByText('1 / 2', { exact: true }).waitFor()
  await search.press('Enter')
  await page.getByText('2 / 2', { exact: true }).waitFor()
  await button('复制选区').click()
  assert.equal(await page.evaluate(() => window.clip), 'demo')
  await button('关闭搜索').click()
  await page.evaluate(() => {
    window.clip = 'line one\nline two'
  })
  await page.keyboard.press('Control+Shift+v')
  await button('取消').click()
  assert.equal(await take(), '')
  await button('粘贴').click()
  await button('确认粘贴').click()
  assert.equal(await take(), '\x1b[200~line one\rline two\x1b[201~')
  await page.evaluate(() => {
    const data = new DataTransfer()
    data.setData('text/plain', 'danger\r')
    document
      .querySelector('.xterm-helper-textarea')
      .dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }))
  })
  await button('确认粘贴').waitFor()
  await page.evaluate(() => window.setVisible(false))
  await button('确认粘贴').waitFor({ state: 'hidden' })
  await page.evaluate(() => window.setVisible(true))
  await page.waitForFunction(() => document.activeElement?.classList.contains('xterm-helper-textarea'))
  assert.equal(await take(), '')
  await page.keyboard.type('pending text')
  assert.equal(await take(), 'pending text')
  await page.evaluate(() => window.draw(''))
  await page.keyboard.type('discard')
  await page.evaluate(() => window.reconnect())
  await page.waitForFunction(
    () =>
      window.draw !== window.lateFrame && document.activeElement?.classList.contains('xterm-helper-textarea'),
  )
  await page.evaluate(() => window.lateFrame('\x1b[6n'))
  await page.keyboard.type('new input')
  assert.equal(await take(), 'new input')
  assert.deepEqual(errors, [])
  console.log(
    'Edge terminal input, IME composition, search, copy, bracketed paste, cancel and tab isolation passed',
  )
} finally {
  await browser?.close()
  await server.close()
}
