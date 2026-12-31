import { chromium } from 'playwright-core'
import { createServer } from 'node:http'
import { readFile, mkdir } from 'node:fs/promises'
import assert from 'node:assert/strict'
const capture = process.env.EASE_SITE_SHOTS === '1'
if (capture) await mkdir('.local', { recursive: true })
const version = JSON.parse(await readFile('package.json', 'utf8')).version
const landing = await readFile('site/index.html', 'utf8')
assert.doesNotMatch(landing, /\?{3,}|\uFFFD/)
assert.match(landing, /断点续传/)
const server = createServer(async (req, res) => {
  const a = new URL(req.url, 'http://localhost')
  if (!a.pathname.startsWith('/EaseShell/') || a.pathname.includes('..')) return res.writeHead(404).end()
  const p = a.pathname.slice(11) || 'index.html'
  try {
    const bytes = await readFile('site/' + p)
    const mime = {
      html: 'text/html; charset=utf-8',
      js: 'text/javascript',
      css: 'text/css',
      png: 'image/png',
      webm: 'video/webm',
      vtt: 'text/vtt',
      svg: 'image/svg+xml',
    }[p.split('.').pop()]
    res.setHeader('Content-Type', mime)
    res.setHeader('Accept-Ranges', 'bytes')
    if (req.headers.range) {
      const [, s, e] = /bytes=(\d+)-(\d*)/.exec(req.headers.range)
      const start = Number(s),
        end = e ? Math.min(Number(e), bytes.length - 1) : bytes.length - 1
      res.setHeader('Content-Range', 'bytes ' + start + '-' + end + '/' + bytes.length)
      return res.writeHead(206).end(bytes.subarray(start, end + 1))
    }
    res.writeHead(200).end(bytes)
  } catch {
    res.writeHead(404).end()
  }
})
await new Promise((r) => server.listen(0, '127.0.0.1', r))
const url = 'http://127.0.0.1:' + server.address().port + '/EaseShell/'
const browser = await chromium.launch({ channel: 'msedge' })
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 960 }, reducedMotion: 'reduce' })
  page.setDefaultTimeout(12000)
  const errors = []
  page.on('pageerror', (e) => errors.push(e.message))
  page.on('response', (r) => {
    if (r.status() >= 400) errors.push(r.status() + ' ' + r.url())
  })
  const take = async (name, fullPage = false) =>
    capture && page.screenshot({ path: '.local/site-' + name + '.png', fullPage })
  const response = await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 45000 })
  assert.equal(response.status(), 200)
  await page.waitForFunction(() => document.querySelector('#shot')?.naturalWidth === 1650)
  await take('desktop')
  await take('full', true)
  const mediaVersion = () =>
    page.evaluate(() => {
      const version = new URL(document.querySelector('script[src]').src).search
      return (
        version &&
        ['#shot', '#phone-screen', '#movie', '#movie track'].every(
          (selector) => new URL(document.querySelector(selector).src).search === version,
        )
      )
    })
  const checkWidth = async (w, h) => {
    await page.setViewportSize({ width: w, height: h })
    await page.evaluate(() => scrollTo(0, 0))
    const bad = await page.evaluate(() =>
      [
        ...document.querySelectorAll(
          'body,nav,.wrap,.copy,.hero-text,.scenes,.scenes button,.actions,.actions a,.platforms,.build,.faq,.steps button,.modes,.modes button,.demo-art,.timeline,.transport,.story,.phone-story,.devices,.questions,footer',
        ),
      ]
        .filter((x) => x.clientWidth > 0 && x.scrollWidth > x.clientWidth + 1)
        .map((x) => x.tagName + '.' + x.className + ' ' + x.scrollWidth + '>' + x.clientWidth),
    )
    assert.deepEqual(bad, [], w + ' ' + JSON.stringify(bad))
  }
  for (const language of ['zh', 'en']) {
    if (language === 'en') await page.click('#language')
    for (const [width, height] of [
      [320, 680],
      [360, 740],
      [375, 812],
      [390, 844],
      [430, 932],
      [620, 800],
      [660, 880],
      [768, 1024],
      [820, 950],
      [1024, 768],
      [1280, 800],
      [1440, 900],
      [1920, 1080],
    ]) {
      await checkWidth(width, height)
      if ([320, 390, 768, 1280].includes(width)) await take(language + width)
    }
    console.log(language, '13 layouts checked')
    await page.setViewportSize({ width: 1300, height: 835 })
    for (const view of ['workspace', 'paste', 'files', 'editor', 'connect', 'settings']) {
      await page.click('#tab-' + view)
      await page.waitForFunction(
        (s) => {
          const img = document.querySelector('#shot')
          return new URL(img.src).pathname.endsWith(s) && img.complete && img.naturalWidth === 1650
        },
        view + '-' + language + '.png',
      )
      assert.equal(await page.locator('[aria-selected=true]').count(), 1)
    }
    await page.keyboard.press('ArrowRight')
    await page.waitForFunction(
      () => document.querySelector('#tab-workspace').getAttribute('aria-selected') === 'true',
    )
    await page.click('.window')
    await page.waitForSelector('#zoom[open]')
    await page.keyboard.press('Escape')
    await page.waitForSelector('#zoom[open]', { state: 'hidden' })
    for (const screen of ['hosts', 'terminal', 'sheet', 'settings', 'files']) {
      await page.locator('[data-phone=' + screen + ']').click()
      await page.waitForFunction(
        (name) => {
          const i = document.querySelector('#phone-screen')
          return new URL(i.src).pathname.endsWith(name) && i.naturalWidth === 780
        },
        'phone-' + screen + '-' + language + '.png',
      )
    }
    await page.locator('.front').click()
    await page.waitForSelector('#zoom[open]')
    await page.locator('.scale').click()
    assert.ok(await page.locator('#zoom.actual').isVisible())
    await page.locator('.close').click()
    await page.locator('#mobile').scrollIntoViewIfNeeded()
    assert.equal(await mediaVersion(), true)
    await take('phones-' + language)
    await page.click('.watch')
    await page.waitForFunction(() => document.querySelector('video').currentTime > 0.3)
    await page.click('.toggle-play')
    assert.equal(await page.evaluate(() => document.querySelector('video').paused), true)
    assert.equal(await page.evaluate(() => document.querySelector('video').controls), false)
    console.log(language, 'duration', await page.evaluate(() => document.querySelector('video').duration))
    await page.evaluate(async () => {
      const v = document.querySelector('video')
      await new Promise((r) => {
        v.addEventListener('seeked', r, { once: true })
        v.currentTime = 7.7
      })
    })
    await page.waitForTimeout(240)
    assert.match(await page.locator('#caption').textContent(), /reports/i)
    assert.equal(
      await page.evaluate(
        () =>
          document.querySelector('#caption').getBoundingClientRect().top >=
          document.querySelector('video').getBoundingClientRect().bottom,
      ),
      true,
    )
    await page.locator('#scrubber').press('ArrowRight')
    await page.waitForFunction(() => document.querySelector('video').currentTime >= 7.79)
    assert.equal(
      await page.evaluate(() => document.querySelector('video').textTracks[0].activeCues.length),
      1,
    )
    await take('movie-' + language)
    await page.locator('.steps button').last().click()
    await page.waitForFunction(() => document.querySelector('#movie').currentTime >= 19.98)
    await page.evaluate(() => document.querySelector('video').pause())
    await page.locator('summary').first().click()
    assert.equal(await page.locator('details[open]').count(), 1)
    await page.locator('summary').first().click()
    await page.setViewportSize({ width: 390, height: 844 })
    await page.locator('#menu').click()
    await page.locator('#links a[href="#mobile"]').click()
    await page.waitForFunction(
      () =>
        location.hash === '#mobile' &&
        document.querySelector('#menu').getAttribute('aria-expanded') === 'false',
    )
    await take('mobile-' + language)
    const portable = await page.locator('a.portable').evaluateAll((links) => links.map((a) => a.href))
    assert.deepEqual(
      portable,
      Array(2).fill(
        'https://github.com/jihanuo/EaseShell/releases/download/v' +
          version +
          '/EaseShell-v' +
          version +
          '-windows-x64.zip',
      ),
    )
    const urls = await page.locator('#get-windows a.primary').evaluateAll((links) => links.map((l) => l.href))
    assert.deepEqual(
      urls,
      Array(1).fill(
        'https://github.com/jihanuo/EaseShell/releases/download/v' +
          version +
          '/EaseShell-v' +
          version +
          '-windows-x64-Setup.exe',
      ),
    )
    assert.equal(
      await page.evaluate(
        () =>
          Array.from(document.querySelectorAll('a[href^="#"]')).filter((a) => !document.querySelector(a.hash))
            .length,
      ),
      0,
    )
    await page.evaluate(() => scrollTo(0, 0))
  }
  await page.reload()
  assert.equal(await page.locator('html').getAttribute('lang'), 'en')
  await page.setViewportSize({ width: 1440, height: 960 })
  await page.goto(url + '?scene=settings#workspace')
  assert.equal(await page.locator('#tab-settings').getAttribute('aria-selected'), 'true')
  assert.match(await page.locator('#shot').getAttribute('src'), /settings-zh\.png\?v=\d+$/)
  await page.locator('#shot').evaluate((img) => img.decode())
  await take('settings-link')
  await page.locator('#language').click()
  assert.match(await page.locator('#shot').getAttribute('src'), /settings-en\.png\?v=\d+$/)
  await page.locator('#tab-connect').click()
  assert.equal(new URL(page.url()).searchParams.get('scene'), 'connect')
  assert.equal(new URL(page.url()).hash, '#workspace')
  await page.locator('[data-phone=settings]').click()
  assert.equal(new URL(page.url()).hash, '#mobile')
  assert.equal(new URL(page.url()).searchParams.get('phone'), 'settings')
  await page.reload()
  assert.match(await page.locator('#shot').getAttribute('src'), /connect-en\.png\?v=\d+$/)
  assert.match(await page.locator('#phone-screen').getAttribute('src'), /phone-settings-en\.png\?v=\d+$/)
  await page.setViewportSize({ width: 390, height: 844 })
  await page.goto(url + '?phone=settings#mobile')
  assert.match(await page.locator('#phone-screen').getAttribute('src'), /phone-settings-zh\.png\?v=\d+$/)
  await page.locator('#phone-screen').evaluate((img) => img.decode())
  await take('phone-link')
  await page.goto(url + '?scene=unknown&phone=unknown#workspace')
  assert.match(await page.locator('#shot').getAttribute('src'), /workspace-zh\.png\?v=\d+$/)
  assert.match(await page.locator('#phone-screen').getAttribute('src'), /phone-files-zh\.png\?v=\d+$/)
  await page.goBack()
  await page.waitForFunction(() =>
    new URL(document.querySelector('#phone-screen').src).pathname.endsWith('phone-settings-zh.png'),
  )
  assert.deepEqual(errors, [])
  const assets = {
    windows: ['windows-x64-Setup.exe', 'windows-x64.zip'],
    linux: ['linux-amd64.deb'],
    macos: ['macos-arm64.dmg', 'macos-x86_64.dmg'],
    android: ['android-arm64-debug.apk'],
  }
  for (const [ua, os, width] of [
    ['Windows NT 10.0; Win64; x64', 'windows', 1440],
    ['X11; Linux x86_64', 'linux', 1280],
    ['Macintosh; Intel Mac OS X 10_15_7', 'macos', 1024],
    ['Linux; Android 14; Mobile', 'android', 390],
    ['iPhone; CPU iPhone OS 18 like Mac OS X', '', 320],
    ['CrOS x86_64', '', 800],
  ]) {
    const test = await browser.newPage({
      userAgent: 'Mozilla/5.0 (' + ua + ')',
      viewport: { width, height: 800 },
      reducedMotion: 'reduce',
    })
    const initialImages = []
    test.on('request', (req) => {
      if (/\.(png|webm)\?/.test(req.url())) initialImages.push(new URL(req.url()).pathname.split('/').pop())
    })
    await test.goto(url + '?lang=en', { waitUntil: 'networkidle' })
    assert.deepEqual(initialImages, ['workspace-en.png'], ua)
    assert.equal(await test.locator('.build:visible').getAttribute('id'), 'get-' + (os || 'windows'))
    const hero = test.locator('#get-app')
    if (os === 'windows') assert.match(await hero.getAttribute('href'), /windows-x64-Setup\.exe$/)
    else {
      assert.equal(await hero.getAttribute('href'), '#start')
      assert.doesNotMatch(await hero.innerText(), /Windows/)
      await hero.click()
    }
    for (const [platform, files] of Object.entries(assets)) {
      const choice = test.locator('[data-os=' + platform + ']')
      await choice.press('Enter')
      assert.equal(await choice.getAttribute('aria-pressed'), 'true')
      assert.equal(new URL(test.url()).searchParams.get('os'), platform)
      const base =
        'https://github.com/jihanuo/EaseShell/releases/download/v' +
        version +
        (platform === 'windows' ? '/' : '-platform.1/')
      assert.deepEqual(
        await test.locator('.build:visible a').evaluateAll((a) => a.map((x) => x.href)),
        files.map((f) => base + 'EaseShell-v' + version + '-' + f),
      )
      assert.equal(
        await test.locator('#release-links a').nth(1).getAttribute('href'),
        base + 'SHA256SUMS.txt',
      )
      assert.equal(await test.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true)
    }
    await test.locator('#language').click()
    assert.match(await test.locator('.build:visible').innerText(), /调试版/)
    await test.reload()
    await test.locator('[data-os=android][aria-pressed=true]').waitFor()
    await test.close()
  }
  console.log('Platform downloads, build types, deep links and deferred media passed')
  console.log('Passed links, view tabs, keyboard, zoom, translated URLs, video and display geometry', url)
} finally {
  await browser.close()
  server.close()
}
