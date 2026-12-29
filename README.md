<p align="center">
  <img src="src-tauri/icons/icon.png" width="74" height="74" alt="">
</p>

<h1 align="center">EaseShell</h1>

<p align="center"><strong>Lightweight SSH. Fast switching. Easy file transfers.</strong></p>

<p align="center">
  <a href="https://github.com/jihanuo/EaseShell/releases/download/v0.1.0-alpha.2/EaseShell-v0.1.0-alpha.2-windows-x64.zip">Download for Windows x64</a> ·
  <a href="https://jihanuo.github.io/EaseShell/?lang=en">Website</a> ·
  <a href="https://github.com/jihanuo/EaseShell/releases/tag/v0.1.0-alpha.2">Release notes</a> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

![EaseShell with an SSH session next to its SFTP file browser](site/images/workspace-en.png)

EaseShell keeps a terminal and a visual file manager on the same SSH connection. Drop a project folder onto a server, run a command, then drag the results back to your desktop. You can double-click a remote text file to edit it in place.

**v0.1.0-alpha.2 · Windows x64 developer preview · 4.04 MB ZIP · MIT**
This build is unsigned. Try it on a test host first. Client downloads for macOS, Linux and Android are pending device validation.

## Start in one window

1. [Download the ZIP](https://github.com/jihanuo/EaseShell/releases/download/v0.1.0-alpha.2/EaseShell-v0.1.0-alpha.2-windows-x64.zip), extract every file and run `easeshell.exe`. The desktop app uses [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/).
2. Use the gear at the lower left to select **English**. Choose **Add host** or import static entries from an OpenSSH config file.
3. Paste `alex@server.example:22` with your own details. Choose a password, a private key or one identity from SSH Agent. Confirm the intended host on first connection.
4. Choose **Split terminal and files**. Drop a local file onto the destination folder. To download, drag a remote item to an empty part of your desktop or a File Explorer folder, then confirm.

| In the workspace | What you can do |
| --- | --- |
| Hosts | Group and pin hosts, duplicate profiles, search by user or address, reopen recent connections. |
| Terminals | Use two independent shells side by side, search output, review multiline pastes and switch between ten [palettes](docs/PALETTES.md). |
| Files | Follow an OSC 7 directory report, browse two folders, copy, move, rename or edit Unix permissions. |
| Transfers | Queue files or folders, set 1–3 concurrent hosts, pause and resume with a check of the transferred bytes. |
| Remote text | Search and replace, choose an encoding and line endings. If the remote file changes, a save stops and keeps the draft open. |

| Dual file panes | Remote editing |
| --- | --- |
| [![Two remote folders](site/images/files-en.png)](site/images/files-en.png) | [![Editing a YAML file](site/images/editor-en.png)](site/images/editor-en.png) |

[Screenshots](site/images/connect-en.png) use the actual application UI with fictional data. The animated walkthrough and screenshots on the website use a local demonstration workspace.

## Shortcuts

| Keys | Action |
| --- | --- |
| Ctrl + Shift + P | Find an action, open tab or host |
| Ctrl + Shift + T | New terminal on the current connection |
| Ctrl + Tab / Ctrl + Shift + Tab | Next / previous tab |
| Ctrl + Shift + Page Up / Page Down | Move the active tab |
| Ctrl + Shift + C / V / F | Copy, paste or search terminal output |
| Ctrl + L | Enter a path in the file browser |
| Ctrl + F / H / S | Find, replace or save in the editor |

## Preview limits

- **Windows** supports dropping onto an empty local folder area or the desktop. Use the Download button for other destinations. End-to-end mouse gestures across all Explorer configurations still need manual testing.
- **Folder downloads** stop on symbolic links and special files. Already completed files remain in place. If you use the first preview, [upgrade to alpha.2](CHANGELOG.md) before downloading folders.
- **Resume** works during the same connection. A disconnect requires checking the destination and starting a fresh transfer. Each host runs one transfer at a time.
- **Profiles** live under `%APPDATA%\dev.easeshell.client`. The `--portable` flag keeps the workspace database in `EaseShellData` beside the executable. Saved passwords and passphrases still use Windows Credential Manager. Importing static OpenSSH profiles does not run commands or load private keys.
- **Trust** is established on first use. A changed host key stops the connection. The first-use dialog displays the destination without exposing the fingerprint. See the [security notes](SECURITY.md) for limitations.

## Build from source

Install [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), Node.js 22.24 and Rust 1.98.1. The desktop stack uses Vue 3, TypeScript, xterm.js, Tauri 2, Rust, russh and SQLite.

```sh
npm ci --ignore-scripts
npm run build
cargo build --locked -p easeshell --features custom-protocol
```

Read the [contributor guide](CONTRIBUTING.md) for desktop tests, isolated SSH fixtures, packaging and the module layout. Try the [sample workflow](examples/README.md) on a test host. See the [roadmap](ROADMAP.md), [changelog](CHANGELOG.md) and [issues](https://github.com/jihanuo/EaseShell/issues).

EaseShell is available under the [MIT license](LICENSE). Release archives include third-party notices.
