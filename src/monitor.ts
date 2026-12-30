export function parseSample(raw: string, time: number) {
  const fields = new Map(
    raw
      .split(/^@/m)
      .slice(1)
      .map((part) => {
        const [key, ...lines] = part.trim().split(/\r?\n/)
        return [key, lines] as const
      }),
  )
  const cpu = fields.get('cpu') || []
  const ticks = cpu
    .find((l) => /^cpu\s/.test(l))
    ?.trim()
    .split(/\s+/)
    .slice(1, 9)
    .map(Number)
  const mem = new Map(
    (fields.get('mem') || []).map((l) => {
      const [k, n] = l.trim().split(/:\s+/)
      return [k, Number.parseInt(n)] as const
    }),
  )
  const net = new Map<string, number[]>()
  for (const l of fields.get('net') || []) {
    const [name, data] = l.trim().split(':')
    if (!data || name === 'lo' || net.size >= 32) continue
    const v = data.trim().split(/\s+/).map(Number)
    if ([v[0], v[8]].every(Number.isFinite)) net.set(name, [v[0], v[8]])
  }
  const load = (fields.get('load')?.[0] || '').split(/\s+/).slice(0, 3).map(Number)
  const uptime = parseFloat(fields.get('up')?.[0] || '')
  const gpus = (fields.get('gpu') ?? [])
    .map((s) => s.trim())
    .filter((s) => /^\d{1,3}$/.test(s) && +s <= 100)
    .map(Number)
  if (!ticks && !mem.get('MemTotal')) throw Error('unsupported')
  return {
    time,
    ticks,
    cores: cpu.filter((l) => /^cpu\d+\s/.test(l)).length,
    mem,
    net,
    uptime,
    gpu: gpus.length ? Math.max(...gpus) : undefined,
    load: load.length === 3 && load.every(Number.isFinite) ? load : [],
  }
}
export type Sample = ReturnType<typeof parseSample>
export function rates(s: Sample, p?: Sample) {
  const network = new Map<string, number[]>()
  let cpu: number | undefined
  const dt = p ? (s.time - p.time) / 1000 : 0
  if (!p || dt <= 0 || dt > 65 || s.uptime < p.uptime) return { cpu, network }
  if (s.cores === p.cores && s.ticks?.length === 8 && p.ticks?.length === 8) {
    const d = s.ticks.map((v, i) => v - p.ticks![i])
    const total = d.reduce((a, b) => a + b, 0)
    if (total > 0 && d.every((v) => v >= 0 && Number.isFinite(v))) cpu = (100 * (total - d[3] - d[4])) / total
  }
  for (const [name, v] of s.net) {
    const before = p.net.get(name)
    if (before && v.every((x, i) => x >= before[i]))
      network.set(
        name,
        v.map((x, i) => (x - before[i]) / dt),
      )
  }
  return { cpu, network }
}
export function volumes(raw: string) {
  return raw
    .split('\n')
    .flatMap((line) => {
      const m = /^\S+\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)%\s+(\/.*)$/.exec(line.trim())
      return m && +m[1] > 0
        ? [{ path: m[5], total: +m[1], used: +m[2], available: +m[3], percent: +m[4] }]
        : []
    })
    .sort((a, b) => Number(b.path === '/') - Number(a.path === '/'))
}
export function displaySize(kib: number) {
  if (!Number.isFinite(kib) || kib < 0) return '—'
  const i = Math.min(4, Math.max(0, Math.floor(Math.log2(kib * 1024 || 1) / 10)))
  return +((kib * 1024) / 1024 ** i).toFixed(1) + ' ' + ['B', 'KiB', 'MiB', 'GiB', 'TiB'][i]
}
export function memory(s: Sample | undefined, swap = false) {
  const total = s?.mem.get(swap ? 'SwapTotal' : 'MemTotal'),
    free = s?.mem.get(swap ? 'SwapFree' : 'MemAvailable')
  if (total === undefined || free === undefined || free > total || free < 0 || !Number.isFinite(total - free))
    return
  return { used: total - free, total, percent: total ? ((total - free) * 100) / total : 0 }
}
export function monitorCache(live = false) {
  return {
    alert: false,
    alarm: { high: 0, low: 0, raised: false, last: -Infinity },
    live,
    paused: false,
    history: [] as { time: number; value: number }[],
    nic: '',
    last: undefined as Sample | undefined,
    rate: { cpu: undefined as number | undefined, network: new Map<string, number[]>() },
    disks: [] as ReturnType<typeof volumes>,
    diskAt: 0,
  }
}
export const cache = new Map<string, ReturnType<typeof monitorCache>>()
export const inFlightSamples = new Map<string, Promise<string>>()
export function alarmStep(
  state: ReturnType<typeof monitorCache>['alarm'],
  cpu: number | undefined,
  now: number,
) {
  if (cpu == null) {
    state.high = state.low = 0
    return false
  }
  state.high = cpu > 90 ? state.high || now : 0
  state.low = cpu < 80 ? state.low || now : 0
  if (state.low && now - state.low >= 30000) state.raised = false
  if (!state.raised && state.high && now - state.high >= 60000 && now - state.last >= 600000) {
    state.raised = true
    state.last = now
    return true
  }
  return false
}
