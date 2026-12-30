import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import assert from 'node:assert/strict'
const server = await createServer({
  server: { host: '127.0.0.1', port: 0, open: false, watch: null, hmr: false },
})
await server.listen()
const browser = await chromium.launch({ channel: 'msedge' })
try {
  const p = await browser.newPage({ viewport: { width: 1300, height: 800 } })
  p.setDefaultTimeout(15000)
  const errors = []
  p.on('pageerror', (e) => errors.push(e.message))
  await p.addInitScript(() => {
    window.count = 0
    window.liveSessions = [
      [
        {
          id: 'host',
          name: '开发机',
          address: 'localhost',
          user: 'demo',
          revision: 1,
          port: 22,
          group: '',
          auth: 'password',
        },
        'gen',
        true,
        false,
      ],
    ]
    window.readSample = ({ group, generation }) => {
      if (generation !== 'gen') throw Error('bad generation')
      if (group === 'disks') return '/dev/a 100 36 59 38% /mnt/test space'
      if (group === 'processes') return '22 8.1 450 demo-task'
      let i = ++window.count
      return (
        '@cpu\ncpu ' +
        350 * i +
        ' 0 0 ' +
        600 * i +
        ' ' +
        50 * i +
        ' 0 0 0 7 8\ncpu0 1\n@mem\nMemTotal: 16777216 kB\nMemAvailable: 6291456 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n@net\neth0: ' +
        i * 12345 +
        ' 0 0 0 0 0 0 0 ' +
        i * 789 +
        '\n@load\n0.2 0.4 0.3\n@up\n10000 0\n@gpu\n0\n47\n@end'
      )
    }
  })
  await p.goto(server.resolvedUrls.local[0] + 'tests/files.html', { timeout: 90000 })
  const btn = (name) => p.getByRole('button', { name, exact: true }).first()
  const menu = (name) => p.getByRole('menuitem', { name, exact: true }).first()
  await p.waitForFunction(() => window.terminalStarts === 1, null, { timeout: 50000 })
  await p.locator('.ks-name').first().click({ button: 'right' })
  await menu('本地端口转发').click()
  await btn('启动转发').click()
  await p.getByText('127.0.0.1:30001').waitFor()
  await btn('停止转发').click()
  await p.waitForFunction(() => window.forwardPort === null)
  const group = p.locator('.ks-group').first()
  await group.click({ button: 'right' })
  await menu('刷新主机列表').click()
  assert.equal(await p.evaluate(() => window.terminalStarts), 1)
  await p.locator('.ks-name').first().click({ button: 'right' })
  await menu('在新窗口连接').click()
  await p.waitForFunction(() => window.requestedWindow === 'host')
  await btn('新建窗口').click()
  await p.waitForFunction(() => window.requestedWindow === null)
  const bar = p.locator('.monitor-trigger')
  await bar.filter({ hasText: 'CPU 35%' }).waitFor()
  assert.match(await bar.innerText(), /GPU 47%/)
  await btn('主机状态').click()
  assert.equal(await btn('查看一次').count(), 0)
  await p.locator('.metric').filter({ hasText: '35%' }).waitFor()
  assert.ok(await p.evaluate(() => window.count >= 2))
  assert.equal(await btn('查看进程').count(), 0)
  await p.locator('.metric').filter({ hasText: '38%' }).waitFor()
  await p.locator('.monitor-panel').screenshot({ path: '.local/monitor-check.png' })
  await p.evaluate(() => (document.documentElement.dataset.ease = 'dark'))
  await p.locator('.monitor-panel').screenshot({ path: '.local/monitor-dark.png' })
  await p.locator('.ks-status:has(#monitor-slot)').screenshot({ path: '.local/bar-dark.png' })
  await p.setViewportSize({ width: 800, height: 540 })
  const panel = p.locator('.monitor-panel')
  await p.waitForTimeout(200)
  assert.ok(await panel.evaluate((el) => el.scrollWidth <= el.clientWidth))
  assert.ok(
    await panel.evaluate(
      (el) => el.getBoundingClientRect().left >= 0 && el.getBoundingClientRect().bottom <= innerHeight,
    ),
  )
  await p.setViewportSize({ width: 1300, height: 800 })
  await btn('详细信息').click()
  await p.getByText('/mnt/test space', { exact: true }).waitFor()
  await btn('查看进程').click()
  await p.getByText(/demo-task/).waitFor()
  await p.locator('.monitor-panel').screenshot({ path: '.local/monitor-detail.png' })
  await btn('返回').click()
  await p.keyboard.press('Escape')
  await p.keyboard.press('Control+Shift+T')
  await p.waitForFunction(() => window.terminalStarts === 2)
  await btn('主机状态').click()
  await p.getByText(/暂停实时更新/).click()
  const count = await p.evaluate(() => window.count)
  await p.getByText(/实时更新 ·/).click()
  await p.waitForFunction((n) => window.count > n, count)
  await p.getByText(/暂停实时更新/).click()
  await btn('详细信息').click()
  await btn('停止监控').click()
  await p.reload({ timeout: 60000 })
  await p.waitForFunction(() => window.terminalStarts === 1)
  await bar.filter({ hasText: '已停止' }).waitFor()
  assert.equal(await p.evaluate(() => window.count), 0)
  await btn('主机状态').click()
  await p.waitForFunction(() => window.count >= 1)
  assert.deepEqual(errors, [])
  console.log(
    'Recovery, context refresh, windows IPC, automatic SSH sampling, GPU, CPU, disks, processes, second terminal and stop passed',
  )
} finally {
  await browser.close()
  await server.close()
}
