import assert from 'node:assert/strict'
import { desktop } from './desktop-fixture.mjs'

await desktop(
  async ({ page, click, btn, dialog, files, press, command }) => {
    const box = page.locator('dialog[open]')
    const compare = () => click('比较差异', box)
    const shot = async (name) => {
      if (process.env.EASE_SHOTS) await box.screenshot({ path: '.local/ux-' + name + '.png' })
    }
    const assertFits = async () => {
      const over = await box.evaluate((el) =>
        [
          el,
          ...el.querySelectorAll(
            '.line,.endpoint,.location,.dirs,.buttons,.navigation,.tools,fieldset,section',
          ),
        ]
          .filter((n) => n.clientWidth && n.scrollWidth > n.clientWidth + 1)
          .map((n) => [n.className, n.scrollWidth, n.clientWidth]),
      )
      assert.deepEqual(over, [])
    }
    await click('打开 备份机 文件')
    await click('连接', dialog)
    await page.locator('[data-file="logs"]').waitFor()
    await files()
    assert.equal(
      await page.evaluate(() =>
        performance
          .getEntriesByType('resource')
          .some((e) => /\/(FolderSync|RemoteEditor|RemotePicker|ImportHosts)\.vue/.test(e.name)),
      ),
      false,
    )
    await command('同步文件夹')
    const original = box.getByLabel('来源目录', { exact: true })
    const target = box.getByLabel('目标目录', { exact: true })
    const compareBtn = btn('比较差异', box)
    await original.waitFor()
    const pathsBefore = await page.evaluate(() => window.paths.length)
    assert.deepEqual(
      await original.evaluate((el) =>
        ['F5', 'r', 'p', 's', 'u'].map((key) => {
          const e = new KeyboardEvent('keydown', {
            key,
            ctrlKey: key !== 'F5',
            bubbles: true,
            cancelable: true,
          })
          el.dispatchEvent(e)
          return e.defaultPrevented
        }),
      ),
      [true, true, true, true, true],
    )
    await press('Control+Shift+P')
    assert.equal(await page.getByRole('combobox', { name: '搜索操作、标签或主机' }).count(), 0)
    assert.equal(await page.evaluate(() => window.paths.length), pathsBefore)
    assert.equal(await original.inputValue(), '/home/demo')
    await box.getByLabel('目标', { exact: true }).selectOption('host')
    await target.fill('/home/demo/child')
    await box.getByText('请选择两个互不包含的目录').waitFor()
    assert.equal(await compareBtn.isDisabled(), true)
    await box.getByLabel('目标', { exact: true }).selectOption('backup')
    await click('浏览目标目录', box)
    const enterPath = box.getByLabel('远程绝对路径')
    const use = btn('选择此目录', box)
    await box.locator('.dirs button').first().waitFor()
    assert.equal(await box.locator('.dirs button').count(), 1)
    await enterPath.fill('/denied')
    await enterPath.press('Enter')
    await box.getByText('目录不可用，请重新选择').waitFor()
    assert.equal(await use.isDisabled(), true)
    await enterPath.fill('/slow')
    await enterPath.press('Enter')
    await page.waitForFunction(() => !!window.finishSlow)
    await click('主目录', box)
    await box.locator('.dirs button').first().waitFor()
    assert.equal(
      await page.evaluate(() =>
        window.stoppedListings.includes(window.listings.find((a) => a.path === '/slow').token),
      ),
      true,
    )
    await page.evaluate(() => window.finishSlow())
    assert.equal(await enterPath.inputValue(), '/home/demo')
    await shot('folders')
    await box.getByPlaceholder('筛选子目录').fill('log')
    await box.getByPlaceholder('筛选子目录').press('Enter')
    await box.getByText('没有子目录').waitFor()
    await click('上一级', box)
    await click('logs', box)
    await use.click()
    assert.equal(await target.inputValue(), '/home/demo/logs')
    await click('浏览目标目录', box)
    await enterPath.fill('/other')
    await press('Escape')
    await target.waitFor()
    assert.equal(await target.inputValue(), '/home/demo/logs')
    await box.getByLabel('排除').fill('.git, *.tmp')
    await click('保存任务', box)
    await box.getByText('任务已保存').waitFor()
    await click('交换两端', box)
    assert.equal(await original.inputValue(), '/home/demo/logs')
    await box.locator('summary').click()
    await box.locator('.saved .grow').first().click()
    const originalCompare = await compareBtn.elementHandle()
    await compare()
    const query = box.getByLabel('筛选路径')
    await query.waitFor()
    assert.equal(await compareBtn.evaluate((el, previous) => el === previous, originalCompare), true)
    await originalCompare.dispose()
    const filter = box.getByLabel('差异类型')
    const apply = box.locator('footer .primary')
    const confirm = box.getByRole('checkbox', { name: /确认替换/ })
    const spec = await page.evaluate(() => window.syncArgs)
    assert.deepEqual(spec.ends, [
      { id: 'host', path: '/home/demo' },
      { id: 'backup', path: '/home/demo/logs' },
    ])
    assert.deepEqual(spec.exclude, ['.git', '*.tmp'])
    assert.equal(await box.locator('section label').count(), 100)
    await box.getByText('已选 122 项 · 122 KB').waitFor()
    await shot('changes')
    await click('下一页', box)
    assert.ok((await box.locator('section label').count()) < 100)
    await query.fill('conf')
    await box.getByText('筛选外已选 121 项').waitFor()
    await btn('查看全部已选 · 122', box).click()
    assert.equal(await page.evaluate(() => window.syncSelection), undefined)
    assert.equal(await filter.inputValue(), 'selected')
    assert.equal(await query.inputValue(), '')
    await query.fill('no-such-file')
    await box.getByText('筛选外已选 122 项').waitFor()
    assert.equal(await box.getByRole('button', { name: /同步所选/ }).count(), 0)
    await apply.click()
    assert.equal(await page.evaluate(() => window.syncSelection), undefined)
    assert.equal(await query.inputValue(), '')
    await filter.selectOption('')
    await query.fill('conf')
    assert.equal(await box.locator('section label').count(), 4)
    await click('只选匹配项', box)
    assert.equal(await box.locator('section input:checked').count(), 2)
    assert.equal(await box.locator('section input:disabled').count(), 2)
    await box.getByText('已选 2 项 · 2 KB').waitFor()
    assert.equal(await apply.isDisabled(), true)
    await confirm.check()
    assert.equal(await apply.isDisabled(), false)
    await query.fill('alpha')
    assert.equal(await confirm.count(), 0)
    await btn('查看全部已选 · 2', box).click()
    assert.equal(await page.evaluate(() => window.syncSelection), undefined)
    assert.equal(await confirm.isChecked(), false)
    await filter.selectOption('')
    await query.fill('conf')
    await confirm.check()
    await box.getByText('config/alpha.ini', { exact: true }).click()
    assert.equal(await confirm.isChecked(), false)
    await confirm.check()
    await query.clear()
    await filter.selectOption('selected')
    assert.equal(await box.locator('section label').count(), 1)
    await box.getByText('config/beta.ini').waitFor()
    for (const [width, height] of [
      [800, 540],
      [495, 650],
      [1280, 850],
    ]) {
      await page.setViewportSize({ width, height })
      await assertFits()
    }
    const before = await page.evaluate(() => window.paths.length)
    await page.evaluate(() => (window.deferApply = true))
    await apply.click()
    await click('当前文件后暂停', box)
    await click('继续', box)
    await press('Escape')
    await page.locator('.sync-chip').waitFor()
    await page.evaluate(() => window.finishApply())
    await click('查看同步结果')
    await box.getByText(/同步完成/).waitFor()
    assert.deepEqual(await page.evaluate(() => window.syncSelection), [123])
    assert.equal(await page.evaluate(() => window.paths.length), before + 1)
    await press('Escape')
    await click('传输任务')
    await click('同步文件夹…', dialog)
    await click('选择本机目录', box)
    await click('保存任务', box)
    const saved = await page.evaluate(() => localStorage.getItem('ease:folder-sync:1'))
    assert.doesNotMatch(saved, /test-root/)
    await box.locator('summary').click()
    await box.locator('.saved .grow').first().click()
    assert.equal(await compareBtn.isDisabled(), true)
    await box.getByText(/选择本机目录/).click()
    await page.evaluate(() => {
      window.syncRows = []
      window.deferSync = true
    })
    await compare()
    await press('Escape')
    await page.waitForFunction(() => !!window.finishScan)
    await page.evaluate(() => window.finishScan())
    await click('查看同步结果')
    await box.getByText('两个目录内容一致').waitFor()
    await press('Escape')
    await page.waitForFunction(() =>
      window.syncReleased.some((x) => x.plan === 'sync-id' && x.roots.includes('test-root')),
    )
    console.log(
      'Remote folder browsing, stale replies, conflict review, scoped selection, saved grants and background progress passed',
    )
  },
  () => {
    window.fixtureTheme = 'dark'
    window.profiles = [
      {
        name: '备份机',
        id: 'backup',
        user: 'ops',
        port: 2222,
        address: 'storage.example',
        group: '',
        auth: 'password',
        revision: 1,
      },
    ]
    window.fixtureTree = { '/home/demo/logs': [] }
    const file = (index, action, path) => ({ index, action, path, size: '1024' })
    window.syncRows = [
      ...Array.from({ length: 122 }, (_, i) => file(i, 'create', 'reports/export-' + i + '.log')),
      file(122, 'create', 'config/alpha.ini'),
      file(123, 'conflict', 'config/beta.ini'),
      file(124, 'keep', 'config/gamma.ini'),
      file(125, 'blocked', 'config/delta.ini'),
    ]
    window.syncRows[121].action = 'replace'
  },
)
