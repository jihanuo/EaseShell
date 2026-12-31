// Optional renderer benchmark. Use the same Edge version and fixture on both revisions.
// Usage: node tests/directory-benchmark.mjs [rows] [measured rounds] [reverse|sftp]
import assert from 'node:assert/strict'
import { desktop } from './desktop-fixture.mjs'

const count = Number(process.argv[2] || 3000)
const rounds = Number(process.argv[3] || 5)
const order = process.argv[4] || 'reverse'
assert.ok(Number.isSafeInteger(count) && count >= 1 && count <= 100000)
assert.ok(Number.isSafeInteger(rounds) && rounds >= 1 && rounds <= 30)
assert.ok(['reverse', 'sftp'].includes(order))
const median = (samples) => {
  const a = [...samples].sort((x, y) => x - y)
  return (a[Math.floor(a.length / 2)] + a[Math.floor((a.length - 1) / 2)]) / 2
}

await desktop(
  async ({ page, files, press }) => {
    page.setDefaultTimeout(60000)
    await files()
    await page.evaluate(
      ({ n, order }) => {
        const listing = Array.from({ length: n }, (_, i) => ({
          name: 'log-' + (n - i) + '.txt',
          dir: false,
          regular: true,
          size: 256,
          modified: 1700000000,
          mode: '-rw-r--r--',
        }))
        // Match the Rust client's byte order for these ASCII names before timing the renderer.
        if (order === 'sftp') listing.sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0))
        window.fixtureTree = {
          get '/samples'() {
            window.openStart = performance.now()
            return listing
          },
        }
        window.nextPaint = () =>
          new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)))
      },
      { n: count, order },
    )
    const open = async (path) => {
      await press('Control+l')
      const input = page.locator('.ks-path-input input')
      await input.fill(path)
      await input.press('Enter')
      await input.waitFor({ state: 'detached' })
    }
    const samples = []
    for (let i = 0; i <= rounds; i++) {
      await page.evaluate(() => {
        const list = document.querySelector('.ks-list')
        window.opened = new Promise((resolve) => {
          const observer = new MutationObserver(() => {
            if (list.querySelector('[data-file]')?.dataset.file !== 'log-1.txt') return
            observer.disconnect()
            window.nextPaint().then(() => resolve(Math.round(performance.now() - window.openStart)))
          })
          observer.observe(list, { subtree: true, childList: true })
        })
      })
      await open('/samples')
      await page.locator('[data-file="log-1.txt"]').waitFor()
      const result = await page.evaluate(async () => {
        const openMs = await window.opened
        const list = document.querySelector('.ks-list')
        list.focus()
        const started = performance.now()
        list.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'a', ctrlKey: true, bubbles: true, cancelable: true }),
        )
        await window.nextPaint()
        const selectMs = Math.round(performance.now() - started)
        return {
          openMs,
          selectMs,
          domRows: list.querySelectorAll('[data-file]').length,
          status: document.querySelector('.m4-selection')?.textContent,
        }
      })
      assert.ok(result.status?.includes(String(count)), result.status)
      if (i > 0) samples.push(result)
      await open('/home/demo')
      await page.locator('[data-file="配置文件.txt"]').waitFor()
    }
    console.log(
      JSON.stringify({
        count,
        order,
        viewport: page.viewportSize(),
        rounds,
        warmup: 1,
        browser: page.context().browser().version(),
        domRows: samples.map((s) => s.domRows),
        openMs: samples.map((s) => s.openMs),
        selectMs: samples.map((s) => s.selectMs),
        medianOpenMs: median(samples.map((s) => s.openMs)),
        medianSelectMs: median(samples.map((s) => s.selectMs)),
      }),
    )
  },
  () => {
    window.autoSuccess = true
  },
  { viewport: { width: 1280, height: 720 } },
)
