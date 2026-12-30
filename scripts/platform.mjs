import { execFileSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import { setTimeout as sleep } from 'node:timers/promises'

const platform = process.argv[2]
const suites = {
  windows: ['windows'],
  linux: ['linux', 'linux-files'],
  android: ['android', 'emulator'],
  macos: ['macos'],
  all: ['all', 'linux-files', 'emulator'],
}
const cli =
  process.platform === 'win32' && existsSync('.local/ghcli/bin/gh.exe') ? '.local/ghcli/bin/gh.exe' : 'gh'
const run = (...args) =>
  execFileSync(cli, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()
const jobs = []
for (const suite of suites[platform]) {
  const args = ['workflow', 'run', 'windows.yml', '--ref', 'main', '-f', 'suite=' + suite]
  if (process.argv.includes('--dry-run')) {
    console.log(cli, ...args)
    continue
  }
  const url = run(...args)
  console.log(suite, url)
  const id = url.match(/runs\/(\d+)/)?.[1]
  if (!id) throw Error('Use a recent GitHub CLI that returns a workflow run URL')
  jobs.push({ suite, id })
}
while (jobs.length) {
  for (const job of [...jobs]) {
    const { status, conclusion } = JSON.parse(run('run', 'view', job.id, '--json', 'status,conclusion'))
    if (status !== 'completed') continue
    console.log(job.suite, conclusion)
    if (conclusion !== 'success') process.exitCode = 1
    jobs.splice(jobs.indexOf(job), 1)
  }
  if (jobs.length) await sleep(30000)
}
