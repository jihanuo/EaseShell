// Record only the app fixture, never the desktop. The SSH responses and file picker are simulated.
import { createServer } from 'vite'
import { chromium } from 'playwright-core'
import assert from 'node:assert/strict'
import { mkdir, stat } from 'node:fs/promises'

const server = await createServer({
  server: { host: '127.0.0.1', port: 0, open: false, watch: null, hmr: false },
})
let browser
try {
  await server.listen()
  browser = await chromium.launch({ channel: 'msedge' })
  const url = server.resolvedUrls.local[0] + 'tests/files.html'
  const warm = await browser.newPage()
  await warm.goto(url)
  await warm.locator('.ks-app').waitFor()
  await warm.close()
  await mkdir('site/images', { recursive: true })
  const sample = ['report.py', 'sample.csv']
  const input = await Promise.all(
    sample.map(async (name, i) => ({ name, size: (await stat('examples/' + name)).size, token: 'demo' + i })),
  )
  for (const lang of ['zh', 'en']) {
    const str = (zh, en) => (lang === 'zh' ? zh : en)
    const size = { width: 1220, height: 714 }
    const page = await browser.newPage({
      viewport: size,
      timezoneId: 'Asia/Shanghai',
      recordVideo: { dir: '.local/captures', size },
    })
    const errors = []
    page.on('pageerror', (err) => errors.push(err.message))
    page.setDefaultTimeout(7500)
    await page.addInitScript(
      ({ lang, input }) => {
        window.fixtureTheme = 'dark'
        window.fixtureLanguage = lang === 'zh' ? 'zh-CN' : 'en'
        window.fixtureDir = '/home/alex/reports'
        window.fixtureTree = { [window.fixtureDir]: [] }
        window.stored = true
        window.interactiveTransfer = true
        window.inbox = input.map(({ name, size, token }) => ({
          name,
          size,
          token,
          dir: false,
          regular: true,
          modified: 1798450560,
          mode: '-rw-r--r--',
        }))
        window.fixtureGroups = lang === 'zh' ? ['开发环境', '测试环境'] : ['Development', 'Staging']
        window.fixtureHosts = ['lab-01', 'web-01', 'api-01', 'preview', 'staging-api'].map((name, i) => ({
          id: name,
          revision: 1,
          user: 'alex',
          address: name + '.example',
          port: 22,
          name,
          auth: 'password',
          group: window.fixtureGroups[Number(i >= 3)],
          pinned: i === 0,
        }))
        window.remote = { encoding: 'UTF-8', eol: 'LF', revision: '1', text: '3 rows · 42 requests\n' }
      },
      { lang, input },
    )
    await page.goto(url)
    await page.locator('.ks-server').first().waitFor()
    await page.evaluate(async () => {
      const { emit } = await import('/node_modules/@tauri-apps/api/event.js')
      window.demoEmit = emit
      const note = document.createElement('div')
      note.id = 'caption'
      note.style.cssText =
        'position:fixed;bottom:50px;left:50%;transform:translateX(-50%);z-index:9999;pointer-events:none;padding:12px 24px;border:1px solid #9bb8e250;background:#0c1226f5;color:white;font:500 19px/1.5 "Segoe UI","Microsoft YaHei",sans-serif;white-space:nowrap;border-radius:9px;box-shadow:0 6px 26px #0004'
      const pointer = document.createElement('div')
      pointer.id = 'pointer'
      pointer.style.cssText =
        'position:fixed;top:0;left:0;transform:translate(-50%,-50%);pointer-events:none;z-index:99999;box-sizing:border-box;width:21px;height:21px;background:#9ab6ff50;border:2px solid #b2c4ff;border-radius:50%;box-shadow:0 0 0 5px #89a9ff18;transition:left 320ms ease,top 320ms ease;opacity:0'
      document.body.append(note, pointer)
    })
    const wait = (ms) => page.waitForTimeout(ms)
    const caption = (zh, en) =>
      page.locator('#caption').evaluate((el, t) => (el.textContent = t), str(zh, en))
    const move = async (x, y) => {
      await page.evaluate(
        ([x, y]) =>
          Object.assign(document.getElementById('pointer').style, {
            opacity: '1',
            left: x + 'px',
            top: y + 'px',
          }),
        [x, y],
      )
      await page.mouse.move(x, y)
      await wait(430)
    }
    const hit = async (loc, double = false) => {
      await loc.waitFor()
      const r = await loc.boundingBox()
      await move(r.x + r.width / 2, r.y + r.height / 2)
      await page
        .locator('#pointer')
        .evaluate((el) =>
          el.animate([{ scale: '1' }, { scale: '.68', backgroundColor: '#b2c4ff' }, { scale: '1' }], {
            duration: 300,
          }),
        )
      if (double) await loc.dblclick()
      else await loc.click()
    }
    const button = (zh, en, scope = page) =>
      scope.getByRole('button', { name: str(zh, en), exact: true }).first()
    const prompt =
      '\x1b[38;2;117;214;170malex@lab-01\x1b[0m \x1b[38;2;136;185;254m~/reports\x1b[0m \x1b[32m❯\x1b[0m '
    const output = (t) => page.evaluate((text) => window.outputs[0](text), t)
    const complete = async (n, upload) => {
      await page.waitForFunction((n) => window.historyOfRequests.length === n && !!window.finishJob, n)
      const name = await page.evaluate(() => window.historyOfRequests.at(-1).name)
      await wait(380)
      await page.evaluate(
        ({ name, upload }) => {
          const file = window.inbox.find((f) => f.name === name)
          if (upload) window.fixtureTree[window.fixtureDir].push(file)
          window.finishJob({ name, count: 1, skipped: false })
          window.finishJob = null
        },
        { name, upload },
      )
      return name
    }
    try {
      await caption('双击常用主机，打开终端', 'Double-click a saved host to open a terminal')
      await wait(900)
      await hit(page.locator('.ks-name').first(), true)
      await page.waitForFunction(() => window.terminalStarts === 1)
      await output(prompt)
      await wait(1300)
      await caption('打开分屏，终端和文件并排显示', 'Open files beside the terminal')
      await hit(button('终端与文件分屏', 'Split terminal and files'))
      await wait(1700)
      await caption('把示例脚本和数据拖入远程目录', 'Drop the script and CSV into the remote folder')
      const rect = await page.locator('.ks-columnarea').boundingBox()
      const x = rect.x + rect.width * 0.55,
        y = rect.y + rect.height * 0.45
      await move(1210, y)
      await page.evaluate(() => window.demoEmit('ease-enter', 2))
      await move(x, y)
      await page.evaluate(([x, y]) => window.demoEmit('ease-drag', [x, y, null]), [x, y])
      await wait(1150)
      await page.evaluate(([x, y]) => window.demoEmit('ease-drag', [x, y, { Ok: window.inbox }]), [x, y])
      const modal = page.getByRole('dialog')
      await modal.waitFor()
      await wait(1650)
      await hit(button('上传', 'Upload', modal))
      assert.deepEqual([await complete(1, true), await complete(2, true)].sort(), sample)
      await wait(1200)
      await caption('直接在左边运行脚本，生成报告', 'Run the script in the same workspace')
      await hit(page.locator('.xterm-screen'))
      const command = 'python3 report.py'
      for (const ch of command) {
        await page.keyboard.type(ch)
        await output(ch)
        await wait(83)
      }
      await wait(480)
      await page.keyboard.press('Enter')
      await output('\r\n3 rows · 42 requests\r\n' + prompt)
      await page.evaluate(() => {
        window.fixtureTree[window.fixtureDir].push({
          ...window.inbox[0],
          name: 'report.txt',
          size: 22,
          modified: 1798450630,
        })
      })
      await wait(1450)
      await caption('刷新文件列表，双击查看结果', 'Refresh the list and double-click to review the report')
      await hit(button('刷新', 'Refresh'))
      const result = page.locator('[data-file="report.txt"]')
      await wait(840)
      await hit(result, true)
      await page.getByLabel(str('文件内容', 'File contents')).waitFor()
      await wait(1700)
      await hit(button('关闭编辑器', 'Close editor'))
      await wait(530)
      await caption('选择下载位置，把报告带回本地', 'Download the report to a local folder')
      await hit(result)
      await hit(button('下载', 'Download'))
      await modal.waitFor()
      await wait(1400)
      await hit(button('下载', 'Download', modal))
      assert.equal(await complete(3, false), 'report.txt')
      await caption(
        '完成。终端和目录都还在原处。',
        'Done. Your shell and folder are right where you left them.',
      )
      await wait(2150)
      assert.deepEqual(errors, [])
      assert.ok((await page.evaluate(() => window.terminalInput.join(''))).includes(command))
    } catch (e) {
      await page.screenshot({ path: '.local/record-failure.png' })
      throw e
    }
    const video = page.video()
    await page.close()
    await video.saveAs('site/images/walkthrough-' + lang + '.webm')
    await video.delete()
    console.log('Recorded', lang)
  }
} finally {
  await browser?.close()
  await server.close()
}
