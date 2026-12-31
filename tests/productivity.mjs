import assert from 'node:assert/strict'
import { desktop } from './desktop-fixture.mjs'

await desktop(
  async ({ page, search, dialog, click }) => {
    await search.fill('批处理')
    const current = page.locator('.ks-server.current')
    await current.getByText('ops@a.example').waitFor()
    await search.press('ArrowUp')
    await current.getByText('ops@b.example:2200').waitFor()
    assert.equal(await search.evaluate((el) => el === document.activeElement), true)
    await search.press('ArrowDown')
    await current.getByText('ops@a.example').waitFor()
    await search.press('ArrowDown')
    await search.press('Shift+Enter')
    await dialog.getByText('ops@b.example:2200').waitFor()
    await click('取消', dialog)
    await search.fill('ssh -p 2200 ops@b.example')
    assert.equal(await page.locator('.ks-server').count(), 1)
    await current.getByText('ops@b.example:2200').waitFor()
    await search.fill('ssh -p 2222 demo@new.example')
    await search.press('Enter')
    assert.equal(await dialog.getByLabel('端口').inputValue(), '2222')
    assert.equal(await dialog.getByLabel('主机地址').inputValue(), 'new.example')
    assert.equal(await dialog.getByLabel('用户名').inputValue(), 'demo')
    await click('取消', dialog)
    await click('添加主机')
    await dialog.getByLabel('主机地址').evaluate((el) => {
      const data = new DataTransfer()
      data.setData('text/plain', 'ssh -l user -p3333 demo.example')
      el.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }))
    })
    assert.equal(await dialog.getByLabel('用户名').inputValue(), 'user')
    assert.equal(await dialog.getByLabel('端口').inputValue(), '3333')
    assert.equal(await dialog.getByLabel('主机地址').inputValue(), 'demo.example')
    assert.equal(await page.evaluate(() => window.lastLogin), undefined)
    console.log('Host search selection, SSH paste and temporary connection form passed')
  },
  () => {
    window.fixtureGroups = ['East', 'West']
    window.fixtureHosts = ['a', 'b'].map((id, index) => ({
      id,
      revision: 1,
      group: window.fixtureGroups[index],
      address: id + '.example',
      port: index ? 2200 : 22,
      name: '批处理',
      user: 'ops',
      auth: 'password',
    }))
  },
)

await desktop(
  async ({ page, press, click, dialog, menu, search, command, palette, focus, term, input, output }) => {
    // F01. Password-bearing URIs and ordinary search strings never open a connection.
    await search.fill('ssh://test:password@dev.example:22')
    assert.equal(await page.locator('.quick-host').count(), 0)
    await search.fill('demo@localhost:22')
    await page.locator('.quick-host').waitFor()
    await page.getByRole('button', { name: '打开 开发机 文件', exact: true }).waitFor()
    await search.fill('ssh://ops@[::1]:2222')
    await search.press('Enter')
    assert.equal(await dialog.getByLabel('端口').inputValue(), '2222')
    assert.equal(await dialog.getByLabel('用户名').inputValue(), 'ops')
    assert.equal(await dialog.getByRole('checkbox', { name: '记住密码' }).count(), 0)
    await click('连接', dialog)
    await click('连接', dialog)
    await focus()
    const login = await page.evaluate(() => window.lastLogin)
    assert.match(login.id, /^temp:/)
    assert.equal(login.remember, false)
    const tab = page.locator('.ks-tab').first()
    await tab.click({ button: 'right' })
    await menu('保存为主机…').waitFor()
    await press('Escape')
    await tab.locator('.ks-close').click()
    await tab.waitFor({ state: 'hidden' })
    assert.equal(await page.evaluate(() => window.profiles?.length || 0), 0)
    await term()
    await page.keyboard.type('typed text')
    await page.waitForFunction(() => window.terminalInput.join('') === 'typed text')
    // OSC 7 alone does not provide command navigation.
    await output('\x1b]7;file://localhost/work\x07', 1)
    await press('Control+Shift+P')
    await palette.fill('上一条命令')
    assert.equal(await page.getByRole('option').count(), 0)
    await press('Escape')
    await focus()
    const long = '/var/lib/' + 'log-'.repeat(32) + '中文.tar'
    await output('\r\n' + long + '\r\nhttps://example.test/demo deadbeef\r\n"/work/配置文件.txt"\r\n', 1)
    await page.waitForTimeout(150)
    await command('快速选取')
    const quick = page.locator('.quick-pick')
    await quick.waitFor()
    const label = await quick.locator('[title="' + long + '"] kbd').textContent()
    await page.keyboard.type(label.toLowerCase())
    await page.waitForFunction((value) => window.copiedText === value, long)
    await focus()
    assert.equal(await input(), 'typed text')
    await command('快速选取')
    await page.evaluate(() => {
      window.fixtureTree = {
        '/work': Array.from({ length: 51 }, (_, i) => ({
          name: i === 49 ? '配置文件.txt' : 'sample-' + i + '.txt',
          size: 42,
          dir: false,
          regular: true,
          mode: '-rw-r--r--',
          modified: 1700000000,
        })),
      }
    })
    await quick.locator('div').filter({ hasText: '配置文件.txt' }).getByLabel('下载到…').click()
    const chosen = dialog.locator('.pick-list [aria-pressed=true]')
    await chosen.waitFor()
    assert.ok(
      await chosen.evaluate((el) => {
        const bounds = el.parentElement.getBoundingClientRect()
        const row = el.getBoundingClientRect()
        return row.top >= bounds.top && row.bottom <= bounds.bottom
      }),
    )
    await click('下一页', dialog)
    await dialog.getByText('sample-50.txt').waitFor()
    assert.equal(await chosen.count(), 0)
    assert.ok(await dialog.getByRole('button', { name: '下载到…' }).isDisabled())
    const filter = dialog.getByLabel('筛选文件')
    await filter.press('Enter')
    assert.equal(await dialog.locator('.pick-list button').count(), 1)
    await filter.fill('配置')
    await dialog.getByText('配置文件.txt', { exact: true }).click()
    await click('下载到…', dialog)
    await click('下载', dialog)
    await page.waitForFunction(() => window.historyOfRequests.length === 1)
    await focus()
    assert.equal(await page.locator('.ks-tab').count(), 1)
    assert.equal((await page.evaluate(() => window.historyOfRequests[0])).dir, '/work')
    assert.equal(await input(), 'typed text')
    // Only explicit command markers enable output and one-shot alerts.
    await output('\x1b]133;C\x07two lines\r\n输出完成\r\n', 1)
    await page.waitForTimeout(100)
    await command('命令结束时提醒我')
    await output('\x1b]133;D;0\x07', 1)
    await page.getByText('命令已结束，退出码 0').waitFor()
    await command('复制本段输出')
    await page.waitForFunction(() => window.copiedText === 'two lines\n输出完成')
    assert.equal(await input(), 'typed text')
    // Saved snippets have no automatic execution or stored parameter values.
    await command('新建命令片段')
    await dialog.getByLabel('名称').fill('显示目录名')
    await dialog.locator('textarea').fill('echo {{name}}')
    await click('保存', dialog)
    await command('显示目录名')
    await dialog.getByLabel('name').fill('sample')
    await dialog.locator('select').selectOption('posix')
    assert.equal(await dialog.locator('.snippet-preview').textContent(), 'echo sample')
    await click('插入终端', dialog)
    await focus()
    await page.waitForTimeout(100)
    assert.equal(await input(), 'typed textecho sample')
    assert.doesNotMatch(await page.evaluate(() => JSON.stringify(window.savedItems)), /sample|typed text/)
    await command('显示目录名')
    assert.equal(await dialog.getByLabel('name').inputValue(), '')
    await click('取消', dialog)
    await tab.click({ button: 'right' })
    await menu('重命名标签').click()
    await dialog.getByLabel('标签名称').fill('日志')
    await click('保存', dialog)
    await tab.getByText('日志').waitFor()
    await tab.click({ button: 'right' })
    await menu('固定标签').click()
    await press('Control+Shift+T')
    await page.waitForFunction(() => window.terminalStarts === 3)
    await press('Control+Shift+T')
    await page.waitForFunction(() => window.terminalStarts === 4)
    const last = page.locator('.ks-tab').last()
    await last.click({ button: 'right' })
    await menu('关闭其他标签').click()
    await page.waitForFunction(() => document.querySelectorAll('.ks-tab').length === 2)
    await tab.getByText('日志').waitFor()
    await command('保存工作区')
    await dialog.getByLabel('名称').fill('值班')
    await click('保存', dialog)
    const data = await page.evaluate(() => window.savedItems[0].data)
    assert.equal(data.tabs.length, 2)
    assert.equal(data.tabs[0].title, '日志')
    assert.equal(data.tabs[0].pinned, true)
    assert.doesNotMatch(JSON.stringify(data), /password|keyPath|command|typed text|output|secret/i)
    await command('值班')
    await click('打开布局', dialog)
    await page.getByText('连接并恢复').waitFor()
    assert.equal(await page.evaluate(() => window.terminalStarts), 4)
    await click('连接并恢复')
    await page.waitForFunction(() => window.terminalStarts === 6)
    assert.equal(await input(), 'typed textecho sample')
    console.log(
      'Temporary login, quick select, direct download, OSC 133 output, snippets, pinned tabs and workspace restoration passed',
    )
  },
  () => {
    window.autoSuccess = true
  },
)
