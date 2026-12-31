// Run through preview-sync.ps1. Use the isolated WebView2 instance and both
// temporary SSH listeners created by loopback.py, without replacing the user's clipboard.
import { chromium } from 'playwright-core'
import assert from 'node:assert/strict'
import { mkdir, writeFile, readFile, readdir, unlink } from 'node:fs/promises'
import { join } from 'node:path'

const base = process.env.EASE_TMP
const pass = process.env.EASE_PASSWORD
const ws = process.env.UX_TEST_WS
assert.ok(base && pass && /^ws:\/\/127\.0\.0\.1:\d+\/devtools\/browser\/[a-z0-9-]+$/i.test(ws))
let browser, page
let step = 'test setup'
try {
  const src = join(base, 'remote', 'build'),
    dst = join(base, 'other', 'publish')
  await mkdir(src)
  await mkdir(dst)
  const content = 'content from the first SSH server 你好\n'
  await writeFile(join(src, 'selected.txt'), content)
  await writeFile(join(src, 'leave-out.txt'), 'local-only')
  await writeFile(join(dst, 'remote-only.txt'), 'retained')
  await mkdir(join(base, 'remote', 'many'))
  for (let i = 0; i < 1001; i += 100)
    await Promise.all(
      Array.from({ length: Math.min(100, 1001 - i) }, (_, j) =>
        writeFile(join(base, 'remote', 'many', 'data-' + (i + j) + '.txt'), 'test ' + (i + j)),
      ),
    )
  browser = await chromium.connectOverCDP(ws, { timeout: 13000 })
  const ctx = browser.contexts()[0]
  page = ctx.pages()[0] || (await ctx.waitForEvent('page'))
  page.setDefaultTimeout(10000)
  await page.locator('.ks-app').waitFor()
  assert.ok((await page.title()).includes('EaseShell'))
  const errors = []
  page.on('pageerror', (e) => errors.push(e.message))
  const press = (key) => page.keyboard.press(key)
  const btn = (label, parent = page) => parent.getByRole('button', { name: label, exact: true }).first()
  const click = (label, parent = page) => btn(label, parent).click()
  const dialog = page.getByRole('dialog').first()
  const input = (label) => dialog.getByLabel(label, { exact: true })
  step = 'quick connection parsing'
  const query = page.getByRole('textbox', { name: '搜索主机' })
  await query.fill('ssh -p ' + process.env.EASE_PORT + ' demo@127.0.0.1')
  await query.press('Enter')
  assert.equal(await input('主机地址').inputValue(), '127.0.0.1')
  assert.equal(await input('用户名').inputValue(), 'demo')
  assert.equal(await input('端口').inputValue(), process.env.EASE_PORT)
  await click('取消', dialog)
  await query.fill('')
  console.log('Packaged UI and quick connection address parsing verified')
  async function add(name, port) {
    step = 'connect ' + name
    await click('添加主机')
    await input('主机别名').fill(name)
    await input('主机地址').fill('ssh -p ' + port + ' demo@127.0.0.1')
    await input('主机地址').press('Tab')
    assert.equal(await input('端口').inputValue(), port)
    assert.equal(await input('用户名').inputValue(), 'demo')
    await click('保存并连接', dialog)
    await btn('信任并连接', dialog).waitFor()
    await input('密码').fill(pass)
    await click('信任并连接', dialog)
    await dialog.waitFor({ state: 'hidden' })
    await page.locator('.ks-terminal-pane:visible .xterm').waitFor()
    console.log(name + ' SSH connection successful')
  }
  await add('backup', process.env.EASE_SECOND_PORT)
  await add('source', process.env.EASE_PORT)
  step = 'open remote listing'
  await click('打开 source 文件')
  await page.locator('[data-file="welcome.txt"]').waitFor()
  await page.locator('[data-file="many"]').dblclick()
  await page.locator('[data-file="data-0.txt"]').waitFor()
  assert.ok((await page.locator('.ks-entry').count()) < 80)
  await page.locator('.ks-list').focus()
  await press('End')
  await page.locator('[data-file="data-1000.txt"][aria-pressed=true]').waitFor()
  await press('Control+f')
  const f = page.getByPlaceholder('在当前目录中搜索')
  await f.fill('data-835')
  await f.press('ArrowDown')
  await page.locator('[data-file="data-835.txt"][aria-pressed=true]').waitFor()
  await click('关闭搜索')
  await press('Backspace')
  await page.locator('[data-file="build"]').waitFor()
  console.log('1,001 files received over SSH, windowed list, End, filter, ArrowDown and parent passed')
  step = 'leave a slow directory'
  const waitForMarker = async (name) => {
    for (let i = 0; i < 400; i++) {
      try {
        return await readFile(join(base, name), 'utf8')
      } catch (e) {
        if (e.code !== 'ENOENT') throw e
        await new Promise((resolve) => setTimeout(resolve, 25))
      }
    }
    throw new Error('Missing server event: ' + name)
  }
  await writeFile(join(base, 'hold-listing'), '')
  await page.locator('[data-file="many"]').dblclick()
  await waitForMarker('listing-in-flight')
  const root = page.locator('.ks-crumb-trail button').first()
  await root.click()
  await page.locator('.ks-empty').waitFor({ state: 'hidden' })
  await page.locator('[data-file="build"]').dblclick()
  await page.locator('[data-file="selected.txt"]').waitFor()
  await unlink(join(base, 'hold-listing'))
  await writeFile(join(base, 'resume-listing'), '')
  const listed = Number(await waitForMarker('listing-count'))
  assert.ok(listed >= 0 && listed <= 128, 'Old READDIR kept enumerating files: ' + listed)
  assert.ok(await page.locator('[data-file="selected.txt"]').isVisible())
  await root.click()
  await page.locator('[data-file="build"]').waitFor()
  console.log('Switched folders while the server was waiting. Old channel released after', listed, 'entries')
  step = 'open sync'
  await page.locator('[data-file="build"]').click({ button: 'right' })
  await page.getByRole('menuitem', { name: '同步文件夹…', exact: true }).click()
  await page.locator('.m4-selection > span').getByText('已选 1 个文件夹').waitFor()
  const box = page.locator('dialog[open]')
  const from = box.getByLabel('来源目录', { exact: true })
  assert.equal(await from.inputValue(), '/build')
  await box.getByLabel('目标', { exact: true }).selectOption({ label: 'backup' })
  await click('浏览目标目录', box)
  await click('publish', box)
  await box.getByText('没有子目录').waitFor()
  await click('选择此目录', box)
  assert.equal(await box.getByLabel('目标目录', { exact: true }).inputValue(), '/publish')
  step = 'compare and filter'
  await click('比较差异', box)
  const filter = box.getByLabel('筛选路径')
  await filter.waitFor()
  assert.equal(await box.locator('section label').count(), 3)
  assert.equal(await box.locator('section input:checked').count(), 2)
  await filter.fill('selected')
  await click('只选匹配项', box)
  assert.equal(await box.locator('section input:checked').count(), 1)
  if (process.env.EASE_SHOTS) await page.screenshot({ path: '.local/native-sync-compare.png' })
  step = 'apply selected file'
  await box.locator('footer .primary').click()
  await box.getByText(/同步完成/).waitFor()
  assert.equal(await readFile(join(dst, 'selected.txt'), 'utf8'), content)
  assert.equal(await readFile(join(dst, 'remote-only.txt'), 'utf8'), 'retained')
  assert.deepEqual((await readdir(dst)).sort(), ['remote-only.txt', 'selected.txt'])
  console.log('Filtered remote-to-remote sync copied the chosen UTF-8 file and retained the target-only file')
  step = 'conflict protection'
  await writeFile(join(dst, 'selected.txt'), 'edited on target')
  await click('比较差异', box)
  await filter.waitFor()
  await filter.fill('selected')
  const selected = box.locator('section input')
  assert.equal(await selected.isChecked(), false)
  // The remaining source-only file is checked by default but outside the filter.
  // The primary action should open the review, without copying the other file.
  await box.getByText('筛选外已选 1 项').waitFor()
  assert.equal(await box.getByRole('button', { name: /同步所选/ }).count(), 0)
  if (process.env.EASE_SHOTS) await page.screenshot({ path: '.local/native-sync-review.png' })
  await click('查看全部已选 · 1', box)
  await box.getByText('leave-out.txt', { exact: true }).waitFor()
  assert.deepEqual((await readdir(dst)).sort(), ['remote-only.txt', 'selected.txt'])
  await box.getByLabel('差异类型').selectOption('')
  await click('清空', box)
  await filter.fill('selected')
  await selected.check()
  assert.equal(await box.locator('footer .primary').isDisabled(), true)
  await box.getByRole('checkbox', { name: /确认替换/ }).check()
  assert.equal(await box.locator('footer .primary').isEnabled(), true)
  await selected.uncheck()
  assert.equal(await box.locator('footer .primary').isDisabled(), true)
  await selected.check()
  assert.equal(await box.getByRole('checkbox', { name: /确认替换/ }).isChecked(), false)
  assert.equal(await box.locator('footer .primary').isDisabled(), true)
  await press('Escape')
  await box.waitFor({ state: 'hidden' })
  assert.equal(await readFile(join(dst, 'selected.txt'), 'utf8'), 'edited on target')
  assert.deepEqual(errors, [])
  console.log(
    'Hidden selection reviewed without copying. Target edits unchecked. Replacement requires fresh confirmation. Cancellation retained the original content.',
  )

  // Optional retention check on the disposable WebView. These measurements
  // describe the page's JS heap after collection, not total process memory.
  if (process.env.EASE_SYNC_CYCLES) {
    const cycles = Number(process.env.EASE_SYNC_CYCLES)
    assert.ok(Number.isSafeInteger(cycles) && cycles > 0 && cycles <= 100)
    const cdp = await ctx.newCDPSession(page)
    await page.evaluate(() => {
      window.closedComparisons = []
    })
    const sample = async (iteration, compareMs) => {
      await page.evaluate(
        () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))),
      )
      await cdp.send('HeapProfiler.collectGarbage')
      const { usedSize } = await cdp.send('Runtime.getHeapUsage')
      const { nodes, jsEventListeners } = await cdp.send('Memory.getDOMCounters')
      console.log(JSON.stringify({ iteration, compareMs, usedSize, nodes, jsEventListeners }))
    }
    await sample(0)
    const many = page.locator('[data-file="many"]')
    async function compareMany() {
      await many.click({ button: 'right' })
      await page.getByRole('menuitem', { name: '同步文件夹…', exact: true }).click()
      assert.equal(await from.inputValue(), '/many')
      await box.getByLabel('目标', { exact: true }).selectOption({ label: 'backup' })
      await box.getByLabel('目标目录', { exact: true }).fill('/publish')
      await box.getByLabel('比较方式').selectOption({ label: '快速比较' })
      const start = performance.now()
      await click('比较差异', box)
      await filter
        .or(box.locator('.progress').filter({ hasNotText: '正在比较' }))
        .first()
        .waitFor({
          timeout: 120000,
        })
      if (!(await filter.isVisible())) throw Error(await box.locator('.progress').innerText())
      const compareMs = Math.round(performance.now() - start)
      assert.equal(await box.locator('section label').count(), 100)
      return compareMs
    }
    for (let n = 1; n <= cycles; n++) {
      step = 'directory and comparison cycle ' + n
      await many.dblclick()
      await page.locator('[data-file="data-0.txt"]').waitFor()
      await page.locator('.ks-list').focus()
      await press('End')
      await page.locator('[data-file="data-1000.txt"][aria-pressed=true]').waitFor()
      await press('Backspace')
      const compareMs = await compareMany()
      await filter.fill('data-1000.txt')
      await box.getByText('data-1000.txt', { exact: true }).waitFor()
      await box.evaluate((el) => window.closedComparisons.push(new WeakRef(el)))
      // WebView2 gives Escape to the active search input before the dialog.
      await filter.press('Escape')
      assert.equal(await filter.inputValue(), '')
      await click('关闭弹窗', box)
      await box.waitFor({ state: 'hidden' })
      await sample(n, compareMs)
    }
    // Compare after a quiet interval as well as immediately after closing.
    // Transient DOM references may survive the first collection in WebView2.
    await page.waitForTimeout(3000)
    await sample('idle-3s')
    await page.waitForTimeout(7000)
    await sample('idle-10s')
    const retained = await page.evaluate(() => window.closedComparisons.filter((ref) => ref.deref()).length)
    console.log('Closed comparison dialogs still retained:', retained)
    assert.equal(retained, 0)
    await cdp.detach()
    assert.deepEqual((await readdir(dst)).sort(), ['remote-only.txt', 'selected.txt'])
    assert.equal(await readFile(join(dst, 'selected.txt'), 'utf8'), 'edited on target')
    step = 'apply and verify 1,001 remote files'
    await compareMany()
    await box.locator('footer .primary').click()
    await btn('比较差异', box).waitFor({ timeout: 300000 })
    assert.match(await box.locator('.progress').innerText(), /同步完成/)
    assert.equal((await readdir(dst)).length, 1003)
    for (let i = 0; i <= 1000; i++)
      assert.equal(await readFile(join(dst, 'data-' + i + '.txt'), 'utf8'), 'test ' + i)
    assert.equal(await readFile(join(dst, 'selected.txt'), 'utf8'), 'edited on target')
    assert.equal(await readFile(join(dst, 'remote-only.txt'), 'utf8'), 'retained')
    console.log('1,001 remote files verified byte-for-byte, with both target-only files retained')
    assert.deepEqual(errors, [])
  }
} catch (e) {
  console.error('FAILED ' + step + ' ' + String(e).replaceAll(pass, '[fixture]').slice(0, 680))
  if (page) {
    console.error(
      'UI',
      (
        await page
          .locator('body')
          .innerText()
          .catch(() => '')
      )
        .replaceAll(pass, '[fixture]')
        .slice(-380),
    )
  }
  process.exitCode = 1
} finally {
  if (browser) await browser.close().catch(() => {})
}
