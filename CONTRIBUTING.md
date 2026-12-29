# Contributing · 开发与回归

A good change starts with a task someone could reproduce. Use a sample host such as `server.example` and describe what changed for that user. A short test for a path edge case, a translation fix or a clearer keyboard interaction is welcome.

## Development setup

Install [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), Node.js 22.24, Rust 1.98.1 with rustfmt and clippy, and Python 3.12. Keep the Rust linker and Node on PATH. Tests that render the UI use Edge through Playwright Core. The Windows archive was built with LLVM-MinGW and `x86_64-pc-windows-gnullvm`.

```powershell
npm.cmd ci --ignore-scripts
python -m venv .venv
.venv\Scripts\python.exe -m pip install -r tests/requirements.txt
.\scripts\dev.ps1 doctor
.\scripts\dev.ps1 dev
```

For a quick frontend check, run `npm run check` followed by `npm run build`. The Rust checks are `cargo fmt --all -- --check` and `cargo clippy --locked --workspace --all-targets --features custom-protocol -- -D warnings`.

| Area | Location |
| --- | --- |
| SSH, SFTP, editor, transfer and SSH Agent | `crates/ease-core/src` |
| Native bridge, profile store and Windows integration | `src-tauri/src` |
| Workspace, terminal, profiles, editor and translations | `src` |
| SQLite baseline and numbered migrations | `docs/design/*.sql` |
| Loopback SSH fixture, UI and Windows checks | `tests` |
| GitHub Pages static assets | `site` |

## Windows regression

Run these commands from an interactive desktop. The window test takes focus. The shell target test opens its own Explorer window and briefly creates unique test files on the desktop and in a temporary folder. The credential test creates and removes an entry with a random identifier.

```powershell
.\scripts\dev.ps1 test-v02
.\scripts\dev.ps1 test-large
```

The first command includes the previous suites and runs the connection, terminal, file, editor and transfer workflows against isolated fixtures. The second checks a 1 GiB round trip and needs at least 3 GiB of free temporary space. A real OpenSSH test is opt-in and never runs in CI. Never add personal keys, profile data or a private server address to a fixture.

## Settings and platform checks

The settings catalog and shared state are in `src/settingRows.ts` and `src/settings.ts`. Keep defaults and value limits aligned with `src-tauri/src/storage/behavior.rs`. Add translated labels, runtime behavior and a focused check to `tests/settings.mjs`. Write only validated preferences, never paths or login data.

On a configured Android development machine with Java 17, the Android SDK, the NDK and the Rust Android target, generate the Tauri project, apply the bridge and build the debug application.

```sh
npm run tauri -- android init --ci --skip-targets-install
python scripts/android.py
npm run tauri -- android build --debug --apk --ci --target aarch64
```

The [validation workflow](.github/workflows/windows.yml) also offers dedicated emulator and file-manager suites. Use `emulator` for Android, `linux-files` for X11 and `win-files` for Explorer and WebView2. The system clipboard, Explorer gesture tests and the Android UI driver require disposable CI sessions. Never point these at a personal desktop or device. See [validation](docs/VALIDATION.md) for the distinction between build, emulator and device results.

## Windows release

Run `python scripts/package.py` after installing dependencies. Keep the Rust documentation component installed so the packaging tool can include the standard library notices. The script builds the application, checks the executable dependencies, and writes the ZIP and checksum file under `artifacts`. Check the extracted build using a temporary workspace.

```powershell
.venv\Scripts\python.exe tests/loopback.py powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File tests/window.ps1 -Archive artifacts/EaseShell-v0.2.0-alpha.1-windows-x64.zip
./scripts/measure-windows.ps1 -Archive artifacts/EaseShell-v0.2.0-alpha.1-windows-x64.zip
```

Measure only your own trusted local build. The second command starts the app five times and samples a sixth idle process tree for three minutes after one minute of settling. It uses a fresh workspace under `.local` and writes the measurements to `results.json` in that directory. Keep the desktop available until the sample closes.

## Screenshots and videos

Run `node scripts/showcase.mjs` to refresh screenshots. To record both language versions of the walkthrough with separate WebVTT captions, install Playwright's video encoder once and run the recorder.

```powershell
node node_modules/playwright-core/cli.js install ffmpeg
node scripts/walkthrough.mjs
```

Both scripts use Edge and a local demonstration fixture with simulated hosts. They write the resulting files to `site/images` without opening real profiles. Run `node tests/site.mjs` to verify both languages, the responsive layout, screenshots, keyboard navigation, video captions and downloads before publishing.

## Before a pull request

1. Include the user-visible change, reproduction steps and the checks you ran.
2. Cover both languages, themes, keyboard focus and relevant error paths. Update matching TypeScript and Rust types for bridge changes.
3. Add migration tests for schema changes, and keep lockfiles in sync.
4. Document untested platforms. Use [private reporting](SECURITY.md) for sensitive findings.

## 中文说明

先安装上面列出的环境，在 PowerShell 中执行开发命令。完整回归使用隔离回环 SSH 服务，无需提供真实账号或密钥。桌面测试会切换测试窗口焦点，并在临时目录与桌面短暂创建测试文件。1 GiB 往返测试需要至少 3 GiB 临时空间。

提交时请注明目标、复现步骤、测试结果和未测平台。改动跨进程接口时同步更新前后端字段及测试数据，数据库升级需保留旧配置并验证迁移。截图、日志和问题报告中请勿出现真实账号、主机、密钥或数据库。
