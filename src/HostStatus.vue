<script setup lang="ts">
import { computed, ref, reactive, onMounted, onBeforeUnmount, nextTick, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { Activity, RefreshCw, X, ChevronLeft, ChevronRight } from '@lucide/vue'
import { language } from './i18n'
import { alarmStep } from './monitor'
const emit = defineEmits<{ alert: [] }>()
import {
  rates,
  parseSample,
  displaySize,
  memory,
  volumes,
  cache,
  monitorCache,
  inFlightSamples,
} from './monitor'
const props = defineProps<{
  id: string
  name: string
  generation: string
  interval: number
  phone?: boolean
}>()
const t = (zh: string, en: string) => (language.value === 'en' ? en : zh)
const monitorKey = 'ease:monitor-disabled:' + props.id
function autoSample() {
  if (props.phone) return false
  try {
    return localStorage.getItem(monitorKey) !== '1'
  } catch {
    return true
  }
}
function rememberMonitoring(enabled: boolean) {
  if (props.phone || props.id.startsWith('temp:')) return
  try {
    if (enabled) localStorage.removeItem(monitorKey)
    else localStorage.setItem(monitorKey, '1')
  } catch {
    // Session controls remain usable without persistent preferences.
  }
}
const data = reactive(cache.get(props.generation) ?? monitorCache(autoSample()))
cache.set(props.generation, data)
const anchor = ref<HTMLButtonElement>(),
  panel = ref<HTMLElement>(),
  mounted = ref(false),
  expanded = ref(false)
const loading = ref(false),
  error = ref(false),
  diskError = ref(false),
  partial = ref(false),
  processes = ref<string[]>(),
  procError = ref(false)
const mem = computed(() => memory(data.last)),
  swap = computed(() => memory(data.last, true))
const details = ref(false),
  detailButton = ref<HTMLButtonElement>()
async function back() {
  details.value = false
  await nextTick()
  detailButton.value?.focus()
}
const summary = computed(() => {
  const disk = data.disks.find((d) => d.path === '/') ?? data.disks[0]
  return [
    { label: 'CPU', value: data.rate.cpu, note: t('处理器使用率', 'CPU usage') },
    ...(data.last?.gpu == null
      ? []
      : [{ label: 'GPU', value: data.last.gpu, note: t('最忙的 GPU 使用率', 'Busiest GPU utilization') }]),
    {
      label: t('内存', 'Memory'),
      value: mem.value?.percent,
      note: mem.value ? displaySize(mem.value.used) + ' / ' + displaySize(mem.value.total) : '',
    },
    {
      label: t('磁盘', 'Disk'),
      value: disk?.percent,
      note: disk ? disk.path + ' · ' + t('可用 ', 'Free ') + displaySize(disk.available) : '',
    },
  ]
})
const speed = computed(() => data.rate.network.get(data.nic))
const percent = (n?: number) => (n == null ? '—' : +n.toFixed(1) + '%')
const net = (v: number) => displaySize(v / 1024) + '/s'
const rows = computed(() =>
  (processes.value || []).map((line) => {
    const [pid, cpu, rss, ...name] = line.trim().split(/\s+/)
    return { pid, cpu, rss: Number(rss), name: name.join(' ') }
  }),
)
const spark = computed(() => {
  const pts = data.history
  const first = pts[0]?.time || 0
  const range = (pts.at(-1)?.time || 0) - first || 1
  return pts.map((p) => [1 + (98 * (p.time - first)) / range, 25 - (24 * p.value) / 100].join(',')).join(' ')
})
const uptime = computed(() => {
  const min = Math.floor((data.last?.uptime ?? NaN) / 60)
  if (!Number.isFinite(min)) return '—'
  const days = Math.floor(min / 1440),
    hours = Math.floor((min % 1440) / 60)
  return [days ? days + t(' 天', 'd') : '', hours ? hours + t(' 小时', 'h') : '', (min % 60) + t(' 分', 'm')]
    .filter(Boolean)
    .join(' ')
})
let disposed = false,
  timer = 0,
  epoch = 0,
  failures = 0
function stopTimer() {
  clearTimeout(timer)
}
function cancel() {
  alarmStep(data.alarm, undefined, 0)
  epoch++
  stopTimer()
  loading.value = false
}
function pause() {
  cancel()
  data.live = false
  data.paused = true
}
function stop() {
  rememberMonitoring(false)
  cancel()
  Object.assign(data, monitorCache())
  error.value = false
  diskError.value = false
  processes.value = undefined
  failures = 0
  close()
}
function schedule() {
  stopTimer()
  if (data.live && !document.hidden && !disposed)
    timer = window.setTimeout(
      () => void sample(false),
      1000 * (failures ? [5, 15, 30, 60][Math.min(3, failures - 1)] : props.interval),
    )
}
async function fetchGroup(group: string) {
  const args = { id: props.id, generation: props.generation, group }
  if (group !== 'sample') return invoke<string>('monitor_sample', args)
  const existing = inFlightSamples.get(props.generation)
  if (existing) return existing
  const request = invoke<string>('monitor_sample', args)
  inFlightSamples.set(props.generation, request)
  try {
    return await request
  } finally {
    inFlightSamples.delete(props.generation)
  }
}
async function sample(once: boolean, force = false) {
  if (loading.value || disposed || document.hidden) return
  stopTimer()
  const ticket = ++epoch
  const valid = () => ticket === epoch && !disposed && !document.hidden
  loading.value = true
  try {
    for (let i = 0; i < (once ? 2 : 1); i++) {
      if (i) await new Promise((r) => setTimeout(r, 1000))
      if (!valid()) return
      const raw = await fetchGroup('sample')
      if (!valid()) return
      const next = parseSample(raw, performance.now())
      const prev = data.last
      if (prev && next.uptime < prev.uptime) {
        data.history = []
        data.diskAt = 0
      }
      data.rate = rates(next, prev && next.time - prev.time <= props.interval * 2000 ? prev : undefined)
      if (data.live && data.alert && alarmStep(data.alarm, data.rate.cpu, next.time)) emit('alert')
      if (!next.net.has(data.nic)) data.nic = next.net.size === 1 ? [...next.net.keys()][0] : ''
      data.last = next
      if (data.rate.cpu != null) data.history.push({ time: next.time, value: data.rate.cpu })
      data.history = data.history.filter((p) => next.time - p.time < 300000).slice(-60)
      failures = 0
      error.value = false
    }
    if (expanded.value && (force || !data.diskAt || performance.now() - data.diskAt >= 60000)) {
      try {
        const raw = await fetchGroup('disks')
        if (!valid()) return
        const disks = volumes(raw)
        data.disks = disks.slice(0, 64)
        partial.value = disks.length > 64
        diskError.value = !disks.length
      } catch {
        if (valid()) {
          diskError.value = true
          data.disks = []
        }
      }
      if (valid()) data.diskAt = performance.now()
    }
  } catch (e) {
    if (valid()) {
      error.value = true
      alarmStep(data.alarm, undefined, 0)
      failures++
      if (String(e).includes('unsupported') || String(e) === 'offline') pause()
    }
  } finally {
    if (valid()) {
      loading.value = false
      schedule()
    }
  }
}
async function top() {
  if (loading.value) return
  const ticket = epoch
  loading.value = true
  stopTimer()
  try {
    const raw = await fetchGroup('processes')
    if (ticket !== epoch) return
    processes.value = raw.trim().split('\n').filter(Boolean).slice(0, 10)
    procError.value = !processes.value.length
  } catch {
    if (ticket === epoch) procError.value = true
  } finally {
    if (ticket === epoch) {
      loading.value = false
      schedule()
    }
  }
}
function begin() {
  rememberMonitoring(true)
  data.live = true
  data.paused = false
  void sample(!data.last, true)
}
function visibility() {
  if (document.hidden) cancel()
  else if (data.live || (props.phone && !data.last)) resumeSampling()
}
function resumeSampling() {
  const age = data.last ? performance.now() - data.last.time : Infinity
  if (!data.last || age > props.interval * 2000) void sample(true)
  else if (age >= props.interval * 1000) void sample(false)
  else schedule()
}
function dismiss() {
  close()
  anchor.value?.focus()
}
function handleKey(e: KeyboardEvent) {
  if (props.phone) return
  e.stopPropagation()
  if (e.key === 'Escape') {
    e.preventDefault()
    dismiss()
  }
}
function close() {
  details.value = false
  expanded.value = false
  panel.value?.hidePopover()
}
function position() {
  if (!panel.value || !anchor.value) return
  const r = anchor.value.getBoundingClientRect()
  const el = panel.value
  el.style.right = Math.max(8, Math.min(innerWidth - r.right, innerWidth - 356)) + 'px'
  el.style.bottom = Math.max(10, innerHeight - r.top + 5) + 'px'
}
function show() {
  if (!panel.value || !anchor.value) return
  position()
  panel.value.showPopover()
  expanded.value = true
  if (!data.last && !data.live) begin()
  else if (data.live && (!data.diskAt || performance.now() - data.diskAt >= 60000)) void sample(false)
}
function toggled() {
  expanded.value = !!panel.value?.matches(':popover-open')
  if (!expanded.value) {
    details.value = false
    processes.value = undefined
    procError.value = false
    if (!data.live) cancel()
  }
}
const originTime = performance.timeOrigin
defineExpose({ show })
watch(() => props.interval, schedule)
onMounted(async () => {
  await nextTick()
  if (disposed) return
  mounted.value = !props.phone && !!document.getElementById('monitor-slot')
  if (props.phone) expanded.value = true
  document.addEventListener('visibilitychange', visibility)
  window.addEventListener('resize', position)
  if (props.phone || data.live) resumeSampling()
})
onBeforeUnmount(() => {
  disposed = true
  cancel()
  document.removeEventListener('visibilitychange', visibility)
  window.removeEventListener('resize', position)
})
</script>
<template>
  <Teleport v-if="mounted" to="#monitor-slot">
    <button
      ref="anchor"
      class="monitor-trigger"
      :class="{ stale: error || data.paused }"
      :aria-label="t('主机状态', 'Host status')"
      :title="name + ' · ' + t('主机状态', 'Host status')"
      @click="show"
    >
      <Activity :size="15" /><span v-if="!data.last">{{
        error ? t('状态不可用', 'Unavailable') : data.live ? 'CPU …' : t('已停止', 'Stopped')
      }}</span>
      <span v-else-if="error || !data.live">{{
        error ? t('数据过期', 'Stale') : data.paused ? t('已暂停', 'Paused') : t('状态快照', 'Snapshot')
      }}</span>
      <template v-else
        ><span>CPU {{ percent(data.rate.cpu) }}</span
        ><span v-if="data.last.gpu != null" :title="t('最忙的 GPU 使用率', 'Busiest GPU utilization')"
          >GPU {{ percent(data.last.gpu) }}</span
        ><span class="memory">{{ t('内存', 'RAM') }} {{ percent(mem?.percent) }}</span
        ><span v-if="speed" class="traffic">↓{{ net(speed[0]) }} ↑{{ net(speed[1]) }}</span></template
      >
    </button>
  </Teleport>
  <section
    ref="panel"
    :popover="phone ? undefined : 'auto'"
    :role="expanded && !phone ? 'dialog' : undefined"
    :class="{ handheld: phone }"
    :aria-label="t('主机状态', 'Host status')"
    class="monitor-panel"
    @toggle="toggled"
    @keydown="handleKey"
  >
    <header>
      <button v-if="details" class="icon" :aria-label="t('返回', 'Back')" @click="back">
        <ChevronLeft />
      </button>
      <strong :title="name">{{
        phone ? (details ? t('详细信息', 'Details') : t('概览', 'Overview')) : name
      }}</strong>
      <small v-if="data.last" :class="{ live: data.live && !error }"
        >{{
          error
            ? t('已过期', 'Stale')
            : data.paused
              ? t('已暂停', 'Paused')
              : data.live
                ? t('实时', 'Live')
                : ''
        }}
        {{ new Date(originTime + data.last.time).toLocaleTimeString([], { hour12: false }) }}</small
      >
      <button
        v-if="data.last || error"
        class="icon"
        :disabled="loading"
        :aria-label="t('刷新', 'Refresh')"
        @click="sample(!data.live, true)"
      >
        <RefreshCw :class="{ spin: loading }" />
      </button>
      <button v-if="!phone" class="icon" @click="dismiss" :aria-label="t('关闭', 'Close')"><X /></button>
    </header>
    <p v-if="error" role="status">{{ t('暂时无法读取主机状态', 'Host metrics unavailable') }}</p>
    <p v-else-if="!data.last">{{ t('正在采样…', 'Sampling…') }}</p>
    <template v-if="data.last">
      <div v-if="!details" class="overview">
        <div
          v-for="row in summary"
          :key="row.label"
          class="metric"
          :title="row.note"
          :class="{ high: (row.value ?? 0) >= 90 }"
        >
          <span>{{ row.label }}</span>
          <div class="track"><i :style="{ width: Math.min(row.value ?? 0, 100) + '%' }" /></div>
          <b>{{ percent(row.value) }}</b>
        </div>
        <div class="network">
          <span>{{ t('网络', 'Network') }}</span>
          <template v-if="speed"
            ><b :title="t('接收', 'Received') + ' · ' + data.nic">↓ {{ net(speed[0]) }}</b
            ><b :title="t('发送', 'Sent') + ' · ' + data.nic">↑ {{ net(speed[1]) }}</b></template
          >
          <button v-else-if="!data.nic && data.last.net.size > 1" @click="details = true">
            {{ t('选择网卡', 'Choose interface') }}
          </button>
          <b v-else>—</b>
        </div>
      </div>
      <div v-else class="more">
        <div class="info">
          <span>{{ t('运行时长', 'Uptime') }}</span>{{ uptime }}
        </div>
        <div class="info">
          <span>CPU · {{ data.last.cores || '—' }} {{ t('核', 'cores') }}</span>
          <svg v-if="data.history.length > 2" width="100" height="26" viewBox="0 0 100 26">
            <polyline :points="spark" fill="none" stroke="currentColor" stroke-width="1.7" /></svg
          >{{ percent(data.rate.cpu) }}
        </div>
        <div class="info">
          <span>{{ t('负载', 'Load') }} · 1 / 5 / 15 min</span>{{ data.last.load.join(' / ') || '—' }}
        </div>
        <div class="info" v-for="(m, i) in [mem, swap]" :key="i">
          <span>{{ i ? 'Swap' : t('内存', 'Memory') }}</span>{{
            m?.total
              ? displaySize(m.used) + ' / ' + displaySize(m.total)
              : m?.total === 0
                ? t('未启用', 'Off')
                : '—'
          }}
        </div>
        <div class="info">
          <span>{{ t('网卡', 'Interface') }}</span><select
            v-model="data.nic"
            :aria-label="t('网卡', 'Interface')"
          >
            <option value="">—</option>
            <option v-for="n in data.last.net.keys()" :key="n">{{ n }}</option>
          </select>
        </div>
        <div class="info heading">
          <strong>{{ t('磁盘', 'Disk') }}</strong><small>{{ t('可用 / 总量', 'Free / total') }}</small>
        </div>
        <small v-if="diskError || !data.diskAt">{{
          diskError ? t('容量不可用', 'Unavailable') : t('等待刷新', 'Refresh to load')
        }}</small>
        <div class="info volume" v-for="(d, i) in data.disks" :key="i">
          <span :title="d.path">{{ d.path }}</span><small
            >{{ displaySize(d.available) }} / {{ displaySize(d.total) }}</small
          ><b>{{ d.percent }}%</b>
        </div>
        <small v-if="partial">{{ t('仅显示前 64 项', 'First 64 entries') }}</small>
        <div class="info heading">
          <button :disabled="loading" @click="processes?.length ? (processes = undefined) : top()">
            {{ processes?.length ? t('收起进程', 'Hide processes') : t('查看进程', 'Show processes') }}
          </button>
          <button
            v-if="processes?.length"
            class="icon"
            :disabled="loading"
            @click="top"
            :aria-label="t('刷新进程', 'Refresh processes')"
          >
            <RefreshCw />
          </button>
        </div>
        <table v-if="processes?.length">
          <thead>
            <tr>
              <th>{{ t('名称', 'Name') }}</th>
              <th>PID</th>
              <th>CPU</th>
              <th>RSS</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="row in rows" :key="row.pid">
              <td :title="row.name">{{ row.name }}</td>
              <td>{{ row.pid }}</td>
              <td>{{ row.cpu }}%</td>
              <td>{{ displaySize(row.rss) }}</td>
            </tr>
          </tbody>
        </table>
        <small v-if="procError">{{ t('无法读取进程', 'Processes unavailable') }}</small>
        <label v-if="data.live && !phone"
          ><input type="checkbox" v-model="data.alert" @change="data.alarm = monitorCache().alarm" />{{
            t('CPU 连续 1 分钟高于 90% 时提醒', 'Alert after 1 min above 90% CPU')
          }}</label
        >
      </div>
    </template>
    <footer v-if="data.last && (!phone || !details)">
      <button v-if="!details" ref="detailButton" @click="details = true">
        {{ t('详细信息', 'Details') }}<ChevronRight />
      </button>
      <button v-else-if="!phone" @click="stop">{{ t('停止监控', 'Stop monitoring') }}</button>
      <button
        v-if="!phone"
        class="live-action"
        :disabled="loading && !data.live"
        @click="data.live ? pause() : begin()"
      >
        <i :class="{ running: data.live }" />{{
          data.live ? t('暂停实时更新', 'Pause') : t('实时更新', 'Go live')
        }}
        · {{ interval }} s
      </button>
    </footer>
  </section>
</template>
<style scoped>
.monitor-panel {
  position: fixed;
  inset: auto;
  width: min(344px, calc(100vw - 16px));
  max-height: calc(100dvh - 105px);
  margin: 0;
  padding: 0 16px;
  overflow: auto;
  overscroll-behavior: contain;
  border: 1px solid var(--edge);
  border-radius: 9px;
  box-shadow: var(--shadow);
  background: var(--paper);
  color: var(--ink);
  font: var(--small)/1.4 var(--ui);
  font-variant-numeric: tabular-nums;
  --fill: #5081cd;
}
:global([data-ease='dark'] .monitor-panel) {
  --fill: #89aff0;
}
header,
footer,
.info,
.network,
.monitor-panel button,
.monitor-trigger,
label {
  display: flex;
  align-items: center;
  gap: 6px;
}
header,
footer {
  position: sticky;
  background: var(--paper);
  z-index: 1;
}
header {
  top: 0;
  padding: 11px 0 5px;
  gap: 4px;
}
header strong {
  font-size: var(--ui-size);
  flex: 1;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
small,
label {
  font-size: var(--caption);
  color: var(--sub);
}
header small {
  margin-right: 6px;
}
.live {
  color: var(--good);
}
strong,
b {
  font-weight: 600;
}
.monitor-panel button,
select {
  border: none;
  background: none;
  color: var(--sub);
  font: inherit;
  padding: 4px 6px;
  border-radius: 4px;
  cursor: pointer;
}
.monitor-panel button:enabled:hover,
select:hover {
  background: var(--wash);
  color: var(--ink);
}
.monitor-panel .icon {
  padding: 5px;
}
.icon svg,
footer svg {
  width: 15px;
  height: 15px;
}
header button:last-child {
  margin-right: -5px;
}
.monitor-panel button:disabled {
  opacity: 0.55;
  cursor: default;
}
p {
  margin: 8px 0 16px;
  color: var(--sub);
}
.overview {
  padding: 3px 0 9px;
}
.metric,
.network,
.info {
  min-height: 32px;
  color: var(--body);
}
.metric {
  display: grid;
  align-items: center;
  grid-template-columns: 4.1em 1fr 4em;
  gap: 8px;
}
.metric b {
  text-align: right;
  color: var(--ink);
}
.track {
  height: 5px;
  border-radius: 3px;
  background: var(--select);
  overflow: hidden;
}
.track i {
  display: block;
  background: var(--fill);
  height: 100%;
  border-radius: inherit;
}
.high .track i {
  background: var(--danger);
}
.high b {
  color: var(--danger);
}
.network {
  column-gap: 8px;
  flex-wrap: wrap;
}
.network span {
  width: 4.1em;
}
.network b {
  font-weight: 500;
  white-space: nowrap;
}
.network b:last-child {
  margin-left: auto;
}
footer {
  bottom: 0;
  padding: 7px 0;
  border-top: 1px solid var(--line);
  justify-content: space-between;
  flex-wrap: wrap;
}
footer button:first-child,
.heading button:first-child {
  margin-left: -6px;
}
footer button.live-action {
  color: var(--accent);
  margin-right: -6px;
}
.live-action i {
  width: 6px;
  height: 6px;
  border: 1px solid currentColor;
  border-radius: 50%;
}
.live-action i.running {
  background: currentColor;
}
.more {
  padding: 6px 0 10px;
}
.info {
  justify-content: space-between;
  flex-wrap: wrap;
}
.info span {
  color: var(--sub);
}
.info svg {
  color: var(--fill);
}
.heading {
  margin-top: 8px;
  border-top: 1px solid var(--line);
  padding-top: 8px;
}
select {
  max-width: 65%;
  background: var(--paper);
}
.volume span {
  flex: 1;
  min-width: 50px;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  color: var(--ink);
}
label {
  padding: 10px 0;
}
table {
  width: 100%;
  table-layout: fixed;
  font-size: var(--caption);
  border-spacing: 0;
  user-select: text;
}
th,
td {
  text-align: right;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  padding: 4px 0;
  font-weight: 400;
}
th {
  color: var(--sub);
}
th:first-child,
td:first-child {
  text-align: left;
  width: 33%;
}
th:last-child,
td:last-child {
  width: 28%;
}
.monitor-panel.handheld {
  position: static;
  width: 100%;
  max-height: none;
  border: 0;
  box-shadow: none;
  padding: 0 8px;
  background: transparent;
}
.handheld button,
.handheld select {
  min-height: 44px;
}
@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
@media (prefers-reduced-motion: no-preference) {
  .spin {
    animation: spin 1s linear infinite;
  }
}
.monitor-trigger {
  font: inherit;
  display: flex;
  align-items: center;
  gap: 10px;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

:global(.ks-status:has(#monitor-slot)) {
  container-type: inline-size;
  flex-wrap: nowrap;
}
:global(#monitor-slot) {
  order: 0;
  flex-shrink: 0;
}
:global(.ks-status:has(#monitor-slot) .ks-user) {
  order: -1;
  white-space: nowrap;
  overflow: hidden;
  min-width: 0;
}
@container (max-width: 880px) {
  .traffic {
    display: none;
  }
}
@container (max-width: 580px) {
  .memory {
    display: none;
  }
}
@container (max-width: 395px) {
  .monitor-trigger span {
    display: none;
  }
}
</style>
