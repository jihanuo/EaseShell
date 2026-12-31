import { shortcut, confirmPaste, preview, decodeFrame, inputQueue, touchInput } from '../src/terminal.ts'
import test from 'node:test'
import { fileStats, fileWindow, nextFileIndex, sortEntries } from '../src/fileRows.ts'
test('file totals distinguish unknown sizes and folders and exclude skipped transfers', () => {
  const batch = [
    { dir: true, size: 4096 },
    { dir: false, size: null },
    { dir: false, size: 1200, skipped: true },
    { dir: false, size: 214 },
    { dir: true, size: null, skipped: true },
    { dir: false, regular: false, size: 1024 },
  ]
  assert.deepEqual(fileStats(batch), { count: 4, folders: 1, skipped: 2, bytes: 214, unknown: 2 })
  assert.deepEqual(fileStats([{ dir: false, size: 0 }]), {
    count: 1,
    folders: 0,
    skipped: 0,
    bytes: 0,
    unknown: 0,
  })
})
test('file rows stay bounded and cover visible entries at fractional line heights', () => {
  assert.deepEqual(fileWindow(0, 0, 480, 36), { start: 0, end: 0 })
  assert.deepEqual(fileWindow(80, 100, 480, 36), { start: 0, end: 80 })
  for (const height of [220, 675, 1440]) {
    for (const line of [30, 35.75, 44, 63]) {
      for (const top of [-1, 0, 51.2, 1234567, 100000 * line - height, 100000 * line]) {
        const { start, end } = fileWindow(100000, top, height, line)
        assert.ok(start >= 0 && end <= 100000 && end - start <= Math.ceil(height / line) + 21)
        assert.ok(start * line <= Math.max(0, top))
        assert.ok(end * line >= Math.min(100000 * line, top + height))
      }
    }
  }
  assert.equal(nextFileIndex('ArrowUp', -1, 0, 14), -1)
  assert.equal(nextFileIndex('ArrowUp', -1, 5, 14), 4)
  assert.equal(nextFileIndex('PageDown', 100, 102, 14), 101)
  assert.equal(nextFileIndex('PageUp', 8, 102, 14), 0)
  assert.equal(nextFileIndex('ArrowDown', -1, 102, 14), 0)
  assert.equal(nextFileIndex('Escape', 4, 102, 14), -1)
})
test('natural sorting preserves the original SFTP listing and folder preference', () => {
  const rows = [
    { name: 'log-12', size: 5, dir: false },
    { name: 'log-9', size: 20, dir: false },
    { name: 'src', size: null, dir: true },
  ]
  const order = (field, asc, folders) =>
    sortEntries(rows, field, asc, folders, new Intl.Collator('en', { numeric: true })).map((e) => e.name)
  assert.deepEqual(order('name', true, true), ['src', 'log-9', 'log-12'])
  assert.deepEqual(order('size', false, true), ['src', 'log-9', 'log-12'])
  assert.deepEqual(order('size', false, false), ['log-9', 'log-12', 'src'])
  assert.equal(rows[0].name, 'log-12')
})
import { Selection, counts, matches, remotePath, restoreTasks, overlaps } from '../src/sync/review.ts'
test('sync review handles 100k entries, bulk filters and reversible selection', () => {
  const actions = ['create', 'update', 'keep', 'conflict', 'blocked', 'replace', 'mkdir', 'unknown']
  const rows = Array.from({ length: 100000 }, (_, index) => ({
    index,
    action: actions[index % 8],
    size: index % 8 === 6 ? '0' : '1024',
    path: 'folder/' + index + '.txt',
  }))
  const selection = Selection.defaults(rows)
  assert.equal(selection.ids.size, 37500)
  assert.equal(selection.bytes, 25600000)
  assert.equal(selection.replacements, 12500)
  assert.equal(counts(rows).get('keep'), 12500)
  assert.equal(matches(rows, '', 'FOLDER/99999').length, 1)
  assert.equal(matches(rows, '', '', selection.ids).length, 37500)
  for (const r of rows) selection.set(r, true)
  assert.equal(selection.ids.size, 62500)
  assert.equal(selection.bytes, 51200000)
  assert.equal(selection.replacements, 37500)
  for (const r of rows) selection.set(r, false)
  assert.equal(selection.replacements, 0)
  assert.equal(selection.bytes, 0)
  assert.equal(selection.ids.size, 0)
})
test('sync endpoints reject overlapping folders and restored grants', () => {
  for (const v of ['../x', '//share', '/home/../home', '/x\ny']) assert.equal(remotePath(v), false)
  assert.ok(remotePath('/home/工作 区'))
  const root = (path) => ({ id: 'host', path })
  for (const p of ['/', '/tmp', '/tmp//sub', '/tmp/./sub/child/', '/tmp/sub'])
    assert.ok(overlaps([root('/tmp/sub'), root(p)]))
  assert.ok(!overlaps([root('/tmp'), root('/tmp2')]))
  assert.ok(!overlaps([root('/tmp'), { id: 'other', path: '/tmp' }]))
  const [restored] = restoreTasks(
    JSON.stringify([
      {},
      null,
      { ends: [root('/tmp'), { id: '', path: 'expired', label: 'Downloads' }], exclude: '' },
    ]),
  )
  assert.equal(restored.ends[1].path, '')
  assert.equal(restored.ends[1].label, 'Downloads')
  assert.equal(restored.strict, true)
  assert.deepEqual(restoreTasks('{invalid'), [])
})
import {
  compareLists,
  safeError,
  simpleUpload,
  sameProfile,
  snippetPreview,
  pathText,
  fileText,
  quotePath,
  validImage,
} from '../src/exchange.ts'
import { picks, logicalLines } from '../src/terminalTools.ts'
test('desk intake accepts ordinary single files and refuses ambiguous paths', () => {
  const f = { name: 'one', token: 'a', dir: false }
  assert.ok(simpleUpload([f], [], false))
  for (const args of [
    [[f], [], true],
    [[f], [f], false],
    [[f, f], [], false],
    [[{ ...f, dir: true }], [], false],
    [[{ ...f, rejected: 'link' }], [], false],
  ])
    assert.equal(simpleUpload(...args), false)
  for (const p of ['//host/files', 'https://example.org/test', 'C:\\local\\name', '../name', '/name\ncmd'])
    assert.equal(pathText(p), '')
  assert.equal(fileText('"/srv/有 空格.txt"'), '/srv/有 空格.txt')
  assert.equal(quotePath("/home/a'b"), "'/home/a'\\''b'")
  assert.ok(validImage('样本 1.png'))
  assert.equal(validImage('../image.png'), false)
  assert.doesNotMatch(safeError('example@host:22 /user/path.txt'), /example|path.txt/)
})
test('metadata comparison never implies content equality or changes the lists', () => {
  const left = ['same', 'time', 'size', 'left'].map((name) => ({ name, regular: true, size: 1, modified: 2 }))
  const right = [
    left[0],
    { ...left[1], modified: 3 },
    { ...left[2], size: 5 },
    { name: 'right', regular: true },
    { name: 'alias' },
  ]
  const original = JSON.stringify([left, right])
  assert.deepEqual(
    [...compareLists(left, right)],
    [
      ['time', '时间不同'],
      ['size', '大小不同'],
      ['left', '仅左侧'],
      ['right', '仅右侧'],
      ['alias', '未知'],
    ],
  )
  assert.equal(JSON.stringify([left, right]), original)
  const a = { id: 'a', user: 'u', address: 'example.org', port: 22 }
  assert.ok(sameProfile(a, a))
  for (const key of Object.keys(a)) assert.equal(sameProfile(a, { ...a, [key]: 'other' }), false)
  assert.equal(snippetPreview('echo {{name}} {{name}}', { name: '$&' }), 'echo $& $&')
})
test('quick-select merges wrapped rows, preserves hard breaks and deduplicates labels', () => {
  const rows = ['/work/中', '文.txt', '/work/中文.txt', 'https://example.test deadbeef']
  const actual = logicalLines(
    { getLine: (i) => ({ isWrapped: i === 1, translateToString: () => rows[i] }) },
    0,
    3,
  )
  assert.equal(actual.length, 3)
  assert.deepEqual(
    picks(actual).map((x) => [x.value, x.path]),
    [
      ['/work/中文.txt', true],
      ['https://example.test', false],
      ['deadbeef', false],
    ],
  )
})
import {
  terminalDirectory,
  folderCommand,
  nextJob,
  destination,
  endpoint,
  connectionInput,
  matchingHosts,
  quickTarget,
} from '../src/workspace.ts'
test('SSH input extracts only address fields, including the app copy format', () => {
  for (const text of [
    'ssh -p 2200 dev@build.example',
    'ssh -l dev -p2200 build.example',
    'ssh -p 2200 -ldev build.example',
  ]) {
    assert.deepEqual(connectionInput(text), { address: 'build.example', user: 'dev', port: 2200 })
  }
  assert.equal(endpoint(quickTarget('ssh -p 2200 dev@2001:db8::1')), 'dev@[2001:db8::1]:2200')
  assert.equal(quickTarget('ssh server').address, 'server')
  assert.equal(quickTarget('192.0.2.12').address, '192.0.2.12')
  for (const text of [
    'dev',
    'dev ops',
    'ssh -p 0 u@x',
    'ssh -p 2 -p 3 x',
    'ssh -l user other@host',
    'ssh -p 2200 host:22',
    'ssh user:secret@host',
    'ssh -i key user@host',
    'ssh -o Foo=bar host',
    'ssh user@host echo',
    'ssh host;exit',
    'ssh user@host\nnext',
    'ssh -p 65536 host',
    '192.0.2.311',
    'ssh -p 80',
    'ssh -l',
    'ssh -p 22 -f',
    'ssh -t host',
    'ssh user@host/dir',
  ])
    assert.equal(quickTarget(text), undefined, text)
})
test('search combines group, name and account without selecting IP prefixes', () => {
  const hosts = [
    { name: 'worker', address: '192.0.2.12', user: 'alex', port: 22, group: 'West' },
    { name: 'worker', address: '192.0.2.1', user: 'alex', port: 2222, group: 'East' },
  ]
  assert.deepEqual(matchingHosts(hosts, 'east ALE work'), [hosts[1]])
  assert.deepEqual(matchingHosts(hosts, '192.0.2.1'), [hosts[1]])
  assert.deepEqual(matchingHosts(hosts, 'ssh -p 2222 alex@192.0.2.1'), [hosts[1]])
  assert.deepEqual(matchingHosts(hosts, 'ssh alex@192.0.2.1'), [])
  assert.deepEqual(matchingHosts(hosts, 'ssh -p 2222 Bob@192.0.2.1'), [])
})
test('connection addresses accept SSH destinations and reject passwords, paths and options', () => {
  assert.deepEqual(destination('ssh://demo@host.example:2022'), {
    address: 'host.example',
    user: 'demo',
    port: 2022,
  })
  const ipv6 = destination('user@[2001:db8::1]:2200')
  assert.equal(endpoint(ipv6), 'user@[2001:db8::1]:2200')
  assert.equal(destination('::1').address, '::1')
  for (const invalid of [
    'ssh://me:pass@host',
    'user@host:0',
    '-bad',
    'user@x@y',
    'user@host:99999',
    'ssh://host/path',
    'ssh user@host',
    'ssh://[::bad::]',
    '-p 22 host',
  ])
    assert.equal(destination(invalid), undefined, invalid)
})
test('parallel queue respects per-host ordering, paused jobs and the session limit', () => {
  const q = ['a', 'c', 'b', 'b'].map((owner) => ({ owner, state: '排队中' }))
  q[1].state = '已挂起'
  const running = new Set(['a'])
  assert.equal(nextJob(q, running, 1), undefined)
  assert.equal(nextJob(q, running, 2), q[2])
  running.add('b')
  assert.equal(nextJob(q, running, 3), undefined)
  q[1].state = '排队中'
  assert.equal(nextJob(q, running, 3), q[1])
  for (const state of ['已挂起', '已暂停', '正在校验', '正在暂停']) assert.ok(pending({ state }))
})
test('directory reports must be local to the session and commands remain quoted', () => {
  assert.equal(terminalDirectory('file://BOX/home/a%20b/', 'box'), '/home/a b')
  assert.equal(terminalDirectory('file:///', 'box'), '/')
  assert.equal(terminalDirectory('file://[::1]/srv', '::1'), '/srv')
  for (const uri of [
    'file://other/home',
    'file://box@other/home',
    'file:///a%00b',
    'file:///bad%',
    'file:///a%0ab',
    'file:///a/../b',
    'file:relative',
    'file:////share',
    'http://box/dir',
  ])
    assert.equal(terminalDirectory(uri, 'box'), '')
  assert.equal(folderCommand("/a'b"), "cd -- '/a'\\''b'")
  assert.equal(folderCommand('/dir\nnext'), '')
})
import assert from 'node:assert/strict'
import { parseSample, rates, memory, volumes, monitorCache, alarmStep } from '../src/monitor.ts'

test('GPU utilization ignores unavailable readings and reports the busiest GPU', () => {
  const gpu = (values) => parseSample('@mem\nMemTotal: 100 kB\n@gpu\n' + values, 1).gpu
  assert.equal(gpu('N/A\n-1\n101'), undefined)
  assert.equal(gpu('0'), 0)
  assert.equal(gpu(' 47\nN/A\n88\n12'), 88)
})

test('Linux host snapshots use deltas, exclude guest ticks and reset on reboot', () => {
  const make = (i, uptime = 100 + i) =>
    parseSample(
      '@cpu\ncpu ' +
        350 * i +
        ' 0 0 ' +
        600 * i +
        ' ' +
        50 * i +
        ' 0 0 0 ' +
        100 * i +
        ' 0\ncpu0 0\n@mem\nMemTotal: 16 kB\nMemAvailable: 6 kB\n@up\n' +
        uptime +
        ' 0\n@net\neth0: ' +
        10485760 * i +
        ' 0 0 0 0 0 0 0 ' +
        1024 * i,
      5000 * i,
    )
  const first = make(0),
    next = make(1)
  assert.equal(rates(first).cpu, undefined)
  assert.equal(rates(next, first).cpu, 35)
  assert.equal(memory(next).percent, 62.5)
  assert.equal(rates(next, first).network.get('eth0')[0], 2097152)
  assert.equal(rates(make(2, 1), next).cpu, undefined)
  assert.equal(rates(make(20), first).network.size, 0)
  assert.throws(() => parseSample('permission denied', 1))
  assert.equal(volumes('/dev/test 100 36 59 38% /with space')[0].available, 59)
})
test('CPU alarm requires sustained load, resets after a gap and deduplicates', () => {
  const { alarm } = monitorCache()
  assert.equal(alarmStep(alarm, 98, 1), false)
  alarmStep(alarm, undefined, 50000)
  assert.equal(alarmStep(alarm, 98, 60001), false)
  assert.equal(alarmStep(alarm, 98, 120001), true)
  assert.equal(alarmStep(alarm, 98, 130001), false)
  alarmStep(alarm, 60, 140001)
  alarmStep(alarm, 60, 170001)
  assert.equal(alarm.raised, false)
  alarmStep(alarm, 98, 180001)
  assert.equal(alarmStep(alarm, 98, 240001), false)
})
import { available, folderState, join, pending, format } from '../src/workspace.ts'
import { terminalThemes, terminalScheme, themeId } from '../src/terminalThemes.ts'
test('terminal presets have full ANSI palettes and readable default text', () => {
  const ids = new Set(terminalThemes.map((t) => t.id))
  assert.equal(ids.size, terminalThemes.length)
  assert.equal(themeId('unknown'), 'auto')
  assert.equal(terminalScheme('auto', true).id, 'ease-dark')
  assert.equal(terminalScheme('auto', false).id, 'ease-light')
  function luminance(hex) {
    const rgb = hex
      .slice(1)
      .match(/../g)
      .map((x) => Number.parseInt(x, 16) / 255)
    const [r, g, b] = rgb.map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
    return r * 0.2126 + g * 0.7152 + b * 0.0722
  }
  function contrast(x, y) {
    const [low, high] = [luminance(x), luminance(y)].sort((a, b) => a - b)
    return (high + 0.05) / (low + 0.05)
  }
  for (const theme of terminalThemes) {
    const { colors: c, id } = theme
    assert.match(id, /^[a-z-]{1,48}$/)
    assert.equal(terminalScheme(id, !theme.dark), theme)
    for (const color of ['black', 'red', 'green', 'yellow', 'blue', 'magenta', 'cyan', 'white']) {
      assert.match(c[color], /^#[0-9a-f]{6}$/)
      assert.match(c['bright' + color[0].toUpperCase() + color.slice(1)], /^#[0-9a-f]{6}$/)
    }
    assert.ok(contrast(c.foreground, c.background) >= 4.5, id)
    assert.ok(contrast(c.selectionForeground, c.selectionBackground) >= 4.5, id)
    assert.ok(contrast(c.cursor, c.background) >= 3, id)
  }
})
test('independent directory navigation and selection', () => {
  const a = folderState(),
    b = folderState()
  a.past.push('/tmp')
  a.selected.push('same.txt')
  assert.deepEqual(b.past, [])
  assert.deepEqual(b.selected, [])
  assert.equal(join('/', '中文 文件.txt'), '/中文 文件.txt')
})
test('keep both also reserves names within a batch', () => {
  const names = new Set(['x.csv', 'x (1).csv', '.env'])
  assert.equal(available('x.csv', names), 'x (2).csv')
  assert.equal(available('x.csv', names), 'x (3).csv')
  assert.equal(available('.env', names), '.env (1)')
})
test('progress and empty files', () => {
  assert.equal(format(0), '0 B')
  assert.equal(format(null), '—')
  assert.ok(pending({ state: '正在取消' }))
  assert.ok(!pending({ state: '结果待核对' }))
})

test('Ctrl+C, Ctrl+V, Ctrl+K, IME and AltGr stay with xterm', () => {
  for (const key of ['c', 'v', 'k', 'f']) assert.equal(shortcut({ ctrlKey: true, key }), undefined)
  const hot = { ctrlKey: true, shiftKey: true, key: 'C' }
  assert.equal(shortcut(hot), 'copy')
  assert.equal(shortcut({ ...hot, key: 'v' }), 'paste')
  assert.equal(shortcut({ ...hot, key: 'F' }), 'search')
  for (const override of [{ altKey: true }, { isComposing: true }, { keyCode: 229 }])
    assert.equal(shortcut({ ...hot, ...override }), undefined)
})
test('paste review includes trailing newline and escaped control characters', () => {
  assert.equal(confirmPaste('中文 🙂'), false)
  for (const text of ['a\r', 'b\n', 'c\r\nd', '\t', '\x1b[201~', 'a\0b', '\x03'])
    assert.ok(confirmPaste(text))
  assert.equal(preview('a\r\nb\x1b'), 'a↵\nb\\u001b')
})
test('frame sequence and EOF are explicit', () => {
  const raw = new Uint8Array([1, 0, 0, 0, 7, 8]).buffer
  assert.deepEqual([...decodeFrame(raw, 1)], [7, 8])
  assert.throws(() => decodeFrame(raw, 2))
  assert.throws(() => decodeFrame(raw.slice(0, 3), 1))
  assert.equal(decodeFrame(raw.slice(0, 4), 1).length, 0)
})
test('input stays ordered and coalesces adjacent resizes only', async () => {
  const sent = []
  const queue = inputQueue(async (seq, action) => {
    sent.push([seq, action])
  }, assert.fail)
  queue.send({ text: '中文' })
  queue.send({ size: [80, 20] })
  queue.send({ size: [90, 30] })
  queue.send({ text: '\x03' })
  queue.send({ size: [100, 40] })
  await new Promise(setImmediate)
  assert.deepEqual(sent, [
    [1, { text: '中文' }],
    [2, { size: [90, 30] }],
    [3, { text: '\x03' }],
    [4, { size: [100, 40] }],
  ])
})
test('disconnect discards queued input and reconnect starts with no history', async () => {
  const sent = []
  const writer = async (seq, action) => {
    sent.push([seq, action.text])
  }
  const old = inputQueue(writer, assert.fail)
  old.send({ text: 'once' })
  old.send({ text: 'never' })
  old.close()
  old.send({ text: 'late' })
  const fresh = inputQueue(writer, assert.fail)
  await new Promise(setImmediate)
  assert.deepEqual(sent, [[1, 'once']])
  fresh.send({ text: 'new' })
  assert.deepEqual(sent, [
    [1, 'once'],
    [1, 'new'],
  ])
})

test('Android one-shot terminal keys preserve IME input and cursor modes', () => {
  assert.equal(touchInput('c', 'Ctrl'), '\x03')
  assert.equal(touchInput('Tab', ''), '\t')
  assert.equal(touchInput('b', 'Alt'), '\x1bb')
  assert.equal(touchInput('↑', '', true), '\x1bOA')
  assert.equal(touchInput('←', 'Ctrl'), '\x1b[1;5D')
  assert.equal(touchInput('中文', 'Alt'), '中文')
  assert.equal(touchInput('字', 'Ctrl'), '字')
})
