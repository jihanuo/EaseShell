import { desktop } from './desktop-fixture.mjs'
import assert from 'node:assert/strict'

await desktop(
  async ({ page, click, press, menu, dialog, files, command, crumb, pane, row }) => {
    await files()
    const name = '配置文件.txt'
    const file = row(name)
    const folder = row('logs')
    // Measure the renderer only. Native pointer delivery and SFTP are outside this interval.
    const feedback = await folder.evaluate(async (el) => {
      const nextFrame = () => new Promise((resolve) => requestAnimationFrame(resolve))
      const times = []
      for (let i = 0; i < 60; i++) {
        const start = performance.now()
        await window.nativeDrag(el, [{}], 'enter')
        await nextFrame()
        if (!document.querySelector('.ks-drop')?.innerText.includes('/home/demo/logs'))
          throw new Error('Missing folder feedback')
        await nextFrame()
        times.push(performance.now() - start)
        await window.nativeDrag(el, [], 'leave')
        await nextFrame()
        if (document.querySelector('.ks-drop')) throw new Error('Stale drop destination')
      }
      return times.sort((a, b) => a - b)
    })
    console.log('Folder feedback in Edge (60 simulated enters), p95 ms', feedback[56].toFixed(1))
    assert.equal(await page.evaluate(() => window.historyOfRequests.length), 0)
    await file.click()
    await press('Control+Shift+c')
    await page.waitForFunction(() => !!window.exported)
    assert.deepEqual(
      await page.evaluate(() => [window.exported.dir, window.exported.items[0].name, window.exported.drag]),
      ['/home/demo', name, false],
    )
    await file.click({ button: 'right' })
    await menu('更多').hover()
    await page.getByRole('menuitem', { name: /复制到资源管理器/ }).waitFor()
    await press('Escape')
    await page.locator('.file-pop').first().waitFor({ state: 'hidden' })
    assert.equal(await file.getAttribute('aria-pressed'), 'true')
    await folder.click({ modifiers: ['Control'] })
    await file.click({ button: 'right' })
    await menu('下载所选项…').waitFor()
    assert.equal(await menu('重命名').count(), 0)
    await menu('更多').hover()
    await menu('下载后复制…').waitFor()
    assert.equal(await page.getByRole('menuitem', { name: /复制到资源管理器/ }).count(), 0)
    await press('Escape')
    await page.locator('.file-pop').first().waitFor({ state: 'hidden' })
    assert.equal(await page.locator('.ks-entry[aria-pressed=true]').count(), 2)
    await press('Shift+F10')
    await menu('下载所选项…').waitFor()
    await press('Escape')
    await page.locator('.ks-list').click({ button: 'right', position: { x: 25, y: 290 } })
    await menu('当前目录属性').waitFor()
    assert.equal(await menu('删除…').count(), 0)
    await press('Escape')
    await file.click()
    await press('Control+Shift+n')
    await dialog.getByLabel('文件夹名称').waitFor()
    await click('取消', dialog)
    await file.click()
    await press('Control+c')
    await page.waitForFunction(() => window.clip?.remote?.dir === '/home/demo')
    await folder.dblclick()
    await crumb('logs').waitFor()
    await press('Control+v')
    await dialog.getByLabel('远程目标文件夹').waitFor()
    assert.equal(await dialog.getByLabel('远程目标文件夹').inputValue(), '/home/demo/logs')
    await click('复制', dialog)
    await page.waitForFunction(() => window.changes.at(-1)?.action === 'copy')
    assert.equal(await page.evaluate(() => window.changes.at(-1).dir), '/home/demo')
    await file.click()
    await press('Alt+ArrowUp')
    await crumb('logs').waitFor({ state: 'hidden' })
    await page.evaluate(() => {
      const sample = (name, size) => ({ name, regular: true, dir: false, mode: '-', size, modified: 123 })
      window.fixtureTree = { '/home/demo/logs': [sample('配置文件.txt', 17), sample('only.bin', 0)] }
    })
    await folder.click({ button: 'right' })
    await menu('在另一栏打开').click()
    await crumb('logs', 1).waitFor()
    await command('保存这组双栏')
    await dialog.getByLabel('名称').fill('Compare folders')
    await click('保存', dialog)
    const data = await page.evaluate(() => window.savedItems[0].data)
    assert.deepEqual([data.path, data.right], ['/home/demo', '/home/demo/logs'])
    await command('比较当前目录')
    await pane(1).getByText('仅右侧').waitFor()
    await pane(0).getByText('大小不同').waitFor()
    assert.equal(await page.evaluate(() => window.historyOfRequests.length), 0)
    await pane(0).getByLabel('仅显示差异').check()
    await row('only.bin', 1).click()
    await press('F5')
    await pane(0).getByText('大小不同').waitFor({ state: 'hidden' })
    await click('仅保留此栏', pane(1))
    await command('Compare folders')
    await crumb('logs', 1).waitFor()
    await file.click()
    await command('搜索子目录')
    await dialog.getByLabel('名称模式').fill('*.txt')
    await dialog.getByLabel('最小 KiB').fill('0.01')
    await click('搜索', dialog)
    await page.locator('.pick-list button').first().click()
    assert.equal(await page.evaluate(() => window.lastSearch.min), 10)
    await click('定位', dialog)
    await crumb('logs').waitFor()
    await page.waitForFunction(
      () =>
        document.querySelector('[data-pane="0"] [aria-pressed="true"][data-file]')?.dataset.file ===
        '配置文件.txt',
    )
    await page.evaluate(() => (window.deferSearch = true))
    await command('搜索子目录')
    await click('搜索', dialog)
    await click('停止搜索', dialog)
    await page.waitForFunction(() => !!window.stopped)
    await press('Escape')
    await file.click()
    await press('Alt+ArrowUp')
    await crumb('logs').waitFor({ state: 'hidden' })
    await page.evaluate(() => (window.failTokens = ['d1']))
    await file.click()
    await folder.click({ modifiers: ['Control'] })
    await click('下载', pane(0))
    await click('下载', dialog)
    await page.waitForFunction(() => window.historyOfRequests.length === 2)
    await page.locator('.ks-transfer').click()
    await click('复制本批成功项', dialog)
    assert.deepEqual(await page.evaluate(() => window.copied), ['d'])
    await page.locator('.ks-job').first().click({ button: 'right' })
    await menu('复制错误信息').click()
    await page.waitForFunction(() => !!window.copiedText)
    assert.doesNotMatch(await page.evaluate(() => window.copiedText), /fake-user/)
    await page.evaluate(() => (window.failTokens = []))
    await click('重试失败项', dialog)
    await page.waitForFunction(() => window.historyOfRequests.length === 3)
    assert.deepEqual(await page.evaluate(() => window.historyOfRequests.map((j) => j.token)), [
      'd',
      'd1',
      'd1',
    ])
    await click('关闭弹窗', dialog)
    await page.evaluate(() => {
      window.autoSuccess = false
      window.interactiveTransfer = true
      window.copied = undefined
    })
    await file.click()
    await file.click({ button: 'right' })
    await menu('更多').hover()
    await menu('下载后复制…').click()
    await click('下载', dialog)
    await page.waitForFunction(() => !!window.finishJob)
    await page.locator('.ks-transfer').click()
    await click('本批完成时提醒我', dialog)
    await page.evaluate(() => {
      window.changeClip({ text: 'new clipboard' })
      window.finishJob({ name: '配置文件.txt', count: 1, skipped: false })
    })
    await dialog.getByText('剪贴板内容已变化，请重新粘贴').waitFor()
    assert.equal(await page.evaluate(() => window.copied), undefined)
    assert.equal(await dialog.getByText('取消本批提醒').count(), 0)
    assert.equal(await page.evaluate(() => window.terminalInput.length), 0)
    console.log(
      'Context menus, same-session paste, folder pairs, comparison, SFTP search/cancel, partial retry and clipboard race passed',
    )
  },
  () => {
    window.autoSuccess = true
    window.caps = { pasteRemoteIntoOs: true }
  },
)
