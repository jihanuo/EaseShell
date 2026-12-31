import { desktop } from './desktop-fixture.mjs'
import assert from 'node:assert/strict'

const largeFolder = () => {
  const dir = {
    name: 'archive',
    dir: true,
    regular: false,
    size: null,
    modified: 1700000000,
    mode: 'drwxr-xr-x',
  }
  const regular = { dir: false, regular: true, mode: '-rw-r--r--', size: 1024, modified: 1700000000 }
  window.fixtureTree = {
    '/home/demo': [
      dir,
      ...Array.from({ length: 10000 }, (_, i) => ({ ...regular, name: 'report-' + (10000 - i) + '.txt' })),
      { ...regular, name: 'zebra.txt' },
    ],
    '/home/demo/archive': [{ ...regular, name: 'small.txt' }],
  }
  window.autoSuccess = true
}
await desktop(async ({ page, click, press, dialog, row, menu, crumb }) => {
  const box = page.locator('.ks-list')
  const rendered = page.locator('.ks-entry')
  const selected = (name) => row(name).and(page.locator('[aria-pressed=true]'))
  const first = 'report-1.txt'
  await click('打开 开发机 文件')
  await click('连接', dialog)
  await row(first).waitFor()
  assert.ok((await rendered.count()) < 80)
  await box.focus()
  await press('ArrowDown')
  await selected('archive').waitFor()
  assert.equal(await page.locator('.m4-selection > span').innerText(), '已选 1 个文件夹')
  await press('ArrowDown')
  await selected(first).waitFor()
  await press('Shift+ArrowDown')
  assert.equal(await page.locator('.ks-entry[aria-pressed=true]').count(), 2)
  await press('End')
  await selected('zebra.txt').waitFor()
  assert.equal(await page.evaluate(() => document.activeElement.dataset.file), 'zebra.txt')
  await press('ArrowUp')
  await selected('report-10000.txt').waitFor()
  const pageEnd = await box.evaluate((el) => el.scrollTop)
  await press('PageUp')
  assert.ok((await box.evaluate((el) => el.scrollTop)) < pageEnd)
  await press('PageDown')
  await selected('report-10000.txt').waitFor()
  await press('Home')
  await selected('archive').waitFor()
  await press('Shift+R')
  await page.keyboard.type('ep')
  await selected(first).waitFor()
  assert.equal(await page.locator('.ks-entry[aria-pressed=true]').count(), 1)
  await press('Control+a')
  await page.locator('.m4-selection').getByText(/10002/).waitFor()
  assert.ok((await rendered.count()) < 80)
  await press('Escape')
  await page.locator('.m4-selection').waitFor({ state: 'hidden' })
  await press('Home')
  await press('Enter')
  await crumb('archive').waitFor()
  await row('small.txt').waitFor()
  await press('ArrowDown')
  await selected('small.txt').waitFor()
  await press('Backspace')
  await row(first).waitFor()
  await press('Alt+ArrowLeft')
  await row('small.txt').waitFor()
  await press('Alt+ArrowRight')
  await row(first).waitFor()
  await press('Control+l')
  const path = page.getByLabel('远程绝对路径')
  await path.fill('/home/demo/report-6000.txt')
  await path.press('Enter')
  await selected('report-6000.txt').waitFor()
  await box.evaluate((el) => (el.scrollTop = 0))
  await row(first).waitFor()
  assert.ok(await box.evaluate((el) => el === document.activeElement))
  await press('Shift+F10')
  await menu('编辑文件').waitFor()
  await press('Escape')
  await selected('report-6000.txt').waitFor()
  await press('Control+f')
  const query = page.getByPlaceholder('在当前目录中搜索')
  await query.fill('REPORT-7501')
  await query.press('ArrowDown')
  await selected('report-7501.txt').waitFor()
  await press('Control+c')
  await page.waitForFunction(() => window.clip?.remote?.items?.[0]?.name === 'report-7501.txt')
  await click('关闭搜索')
  await box.evaluate((el) => (el.scrollTop = el.scrollHeight))
  await row('zebra.txt').waitFor()
  await page.setViewportSize({ width: 850, height: 530 })
  await box.evaluate((el) => (el.scrollTop = el.scrollHeight))
  await row('zebra.txt').waitFor()
  await row('zebra.txt').click()
  await press('F5')
  await selected('zebra.txt').waitFor()
  await press('Control+c')
  await page.waitForFunction(() => window.clip.remote.items[0]?.name === 'zebra.txt')
  await press('Control+f')
  await query.fill('report')
  await row(first).waitFor()
  assert.equal(await box.evaluate((el) => el.scrollTop), 0)
  assert.ok((await rendered.count()) < 80)
  console.log(
    '10,002 desktop entries: range selection, natural sort, paging, type-ahead, search, history, menu and offscreen reveal passed',
  )
}, largeFolder)

await desktop(
  async ({ page, btn, dialog }) => {
    await btn('打开 开发机 文件').tap()
    await btn('连接', dialog).tap()
    const last = page.locator('.p-files [data-file="zebra.txt"] .p-main')
    const box = page.locator('.p-files')
    await page.locator('.p-files [data-file="archive"]').waitFor()
    assert.ok((await page.locator('.p-files .p-row').count()) < 80)
    await box.evaluate((el) => (el.scrollTop = el.scrollHeight))
    await last.waitFor()
    await last.tap()
    await dialog.getByText('zebra.txt', { exact: true }).waitFor()
    await page.evaluate(() => window.dispatchEvent(new Event('ease-back', { cancelable: true })))
    await btn('搜索文件').tap()
    await page.getByRole('searchbox', { name: '搜索文件' }).fill('report-2027')
    await page.locator('[data-file="report-2027.txt"]').waitFor()
    assert.equal(await page.locator('.p-files .p-row').count(), 1)
    console.log('10,002 mobile entries: scroll to end, touch selection and filtered results passed')
  },
  () => {
    window.caps = { platform: 'android' }
    window.autoSuccess = true
    window.fixtureTree = {
      '/home/demo': [
        { name: 'archive', dir: true, regular: false, size: null },
        ...Array.from({ length: 10000 }, (_, i) => ({
          name: 'report-' + (i + 1) + '.txt',
          regular: true,
          dir: false,
          size: 10,
        })),
        { name: 'zebra.txt', regular: true, dir: false, size: 10 },
      ],
    }
  },
  { hasTouch: true, isMobile: true, viewport: { width: 390, height: 820 } },
)

// Exercise the Mac shortcut mapping in Chromium. Native Finder validation is separate.
await desktop(
  async ({ page, files, row, crumb, press, dialog }) => {
    await files()
    await page.locator('.ks-nav').getByText('⌘ K', { exact: true }).first().waitFor()
    await row('logs').click()
    await press('Meta+ArrowDown')
    await crumb('logs').waitFor()
    await press('Meta+ArrowUp')
    await crumb('logs').waitFor({ state: 'hidden' })
    await row('配置文件.txt').click()
    await press('Enter')
    await dialog.getByLabel('新名称').waitFor()
    await press('Escape')
    assert.equal(await page.evaluate(() => window.changes.length), 0)
    console.log('Mac modifier mapping in Chromium: open folder, parent, Return to rename and cancel passed')
  },
  () => {
    Object.defineProperty(navigator, 'platform', { value: 'MacIntel' })
    window.caps = { platform: 'macos', pasteRemoteIntoOs: false }
    window.autoSuccess = true
  },
)
