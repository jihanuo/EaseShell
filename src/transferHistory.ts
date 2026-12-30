import { pending, type Job } from './workspace'

const prefix = 'ease:unfinished-transfers:v1:'
const ownKey = prefix + crypto.randomUUID()
const maxAge = 7 * 24 * 60 * 60 * 1000
type Receipt = Pick<Job, 'host' | 'upload' | 'path' | 'progress' | 'state'> & { names: string[] }
type Batch = { key: string; updated: number; receipts: Receipt[] }

export function recordUnfinished(jobs: Job[]) {
  try {
    const receipts = jobs
      .filter((job) => pending(job) || ['结果待核对', '部分完成', '失败'].includes(job.state))
      .slice(-100)
      .map(({ host, upload, path, progress, state, entries }) => ({
        host,
        upload,
        path,
        progress,
        state,
        names: entries.slice(0, 3).map((entry) => entry.name),
      }))
    if (receipts.length) localStorage.setItem(ownKey, JSON.stringify({ updated: Date.now(), receipts }))
    else localStorage.removeItem(ownKey)
  } catch {
    // File transfer can continue even when the local history cannot be written.
  }
}

export function unfinishedTransfers(): Batch[] {
  const batches: Batch[] = []
  try {
    for (const key of Object.keys(localStorage)) {
      if (!key.startsWith(prefix) || key === ownKey) continue
      const data = JSON.parse(localStorage.getItem(key) ?? 'null')
      if (!data || !Array.isArray(data.receipts) || typeof data.updated !== 'number') continue
      if (Date.now() - data.updated > maxAge) localStorage.removeItem(key)
      else batches.push({ ...data, key })
    }
  } catch {
    // Valid records already read can still be shown.
  }
  return batches.sort((a, b) => b.updated - a.updated)
}

export function removeTransferRecord(key: string) {
  localStorage.removeItem(key)
}
