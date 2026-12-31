<p align="center">
  <img src="src-tauri/icons/icon.png" width="74" height="74" alt="">
</p>

<h1 align="center">EaseShell</h1>

<p align="center"><strong>Lightweight SSH. Fast switching. Easy file transfers.</strong></p>

<p align="center">
  <a href="https://github.com/jihanuo/EaseShell/releases/download/v0.3.0/EaseShell-v0.3.0-windows-x64-Setup.exe">Download for Windows x64</a> ·
  <a href="https://jihanuo.github.io/EaseShell/?lang=en">Website</a> ·
  <a href="https://github.com/jihanuo/EaseShell/releases/tag/v0.3.0">Release notes</a> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

![EaseShell with an SSH session next to its SFTP file browser](site/images/workspace-en.png)

EaseShell keeps a terminal and a visual file manager on the same SSH connection. Copy files in Explorer, paste them into the terminal, confirm a folder and keep typing. Take the results back to your desktop by dragging them out. You can double-click a remote text file to edit it in place.

**v0.3.0 · Windows x64 developer preview · 4.15 MB Setup · MIT**
The Windows installer is unsigned. [Test builds](https://jihanuo.github.io/EaseShell/?lang=en#start) are available for Ubuntu 24.04 x64, macOS (Apple Silicon and Intel) and Android ARM64 (debug only). See [build notes and limitations](https://github.com/jihanuo/EaseShell/releases/tag/v0.3.0-platform.1).

**New in v0.3.0** · Live host metrics, transfer recovery, workspace restore, optional local drafts and linked folder navigation. Right-click a host for jump connections and local forwarding. Search Ctrl+Shift+P for “Transfer host profiles” or tmux.

## Start in one window

1. [Run Setup](https://github.com/jihanuo/EaseShell/releases/download/v0.3.0/EaseShell-v0.3.0-windows-x64-Setup.exe) for your account or extract the [ZIP](https://github.com/jihanuo/EaseShell/releases/download/v0.3.0/EaseShell-v0.3.0-windows-x64.zip) and run `easeshell.exe`. Close the old app before [upgrading](CHANGELOG.md).
2. Use the gear at the lower left to select **English**. Choose **Add host** or import an OpenSSH config. Review the key filename beside each host. Desktop connections use the first local `IdentityFile` (absolute or `~/` path) and prompt for a missing key.
3. Paste `alex@server.example:22` with your own details. Choose a password, a private key or one identity from SSH Agent. Confirm the intended host on first connection.
4. Open **Split terminal and files**. Copy a local file, press **Ctrl+Shift+V** in the terminal and check the destination. Your unfinished command stays on the line.
5. Run a command and take the result back with **Download**. On Windows, select a regular remote file and press **Ctrl+Shift+C**, then paste in Explorer while the session is open.

[Watch the 26-second demo](https://jihanuo.github.io/EaseShell/?lang=en#demo) · [Try it on a test host](examples/README.md) · [Test results and limits](docs/VALIDATION.md)

| In the workspace | What you can do |
| --- | --- |
| Hosts | Pin profiles, import static OpenSSH entries, or use Ctrl+K to connect once without saving a host. |
| Terminals | Use two independent shells side by side, search output, review multiline pastes and switch between ten [palettes](docs/PALETTES.md). |
| Files | Bookmark folder pairs, compare metadata, search subfolders, edit permissions and follow a terminal that reports its directory. |
| Transfers | Drop or paste files and screenshots, choose how to handle conflicts, retry only failures and copy completed downloads. |
| Remote text | Search and replace, choose an encoding and line endings. If the remote file changes, a save stops and keeps the draft open. |
| Sessions | Name and pin tabs, restore workspace layouts on demand and preview snippets before inserting them. |
| [Settings](docs/SETTINGS.md#english) | Search 32 desktop preferences. Preview the cursor, theme and font, change SSH timeouts, or always confirm uploads. |

| Paste into a terminal | Customize the terminal |
| --- | --- |
| [![Review a paste](site/images/paste-en.png)](site/images/paste-en.png) | [![Settings](site/images/settings-en.png)](docs/SETTINGS.md#english) |

| Dual file panes | Remote editing |
| --- | --- |
| [![Two remote folders](site/images/files-en.png)](site/images/files-en.png) | [![Editing a YAML file](site/images/editor-en.png)](site/images/editor-en.png) |

[Screenshots](site/images/connect-en.png) use the actual application UI with fictional data. The animated walkthrough and screenshots on the website use a local demonstration workspace.

## Shortcuts

| Keys | Action |
| --- | --- |
| Ctrl + , | Open settings |
| Ctrl + K | Search hosts and connect once |
| Ctrl + Shift + P | Find an action, open tab or host |
| Ctrl + Shift + T | New terminal on the current connection |
| Ctrl + Tab / Ctrl + Shift + Tab | Next / previous tab |
| Ctrl + Shift + Page Up / Page Down | Move the active tab |
| Ctrl + Shift + C / V / F | Copy, paste or search terminal output |
| Ctrl + V in Files | Upload from the desktop, or paste a remote copy in this session |
| Ctrl + C in Files | Copy within this SSH connection |
| Ctrl + Shift + C in Files | Offer regular files to Windows File Explorer |
| Ctrl + L | Enter a path in the file browser |
| Ctrl + F / H / S | Find, replace or save in the editor |

## Mobile preview

Tap a host for a terminal or its folder icon for files. Select files with a long press and use the system picker to upload or save them. [Preview the phone UI](https://jihanuo.github.io/EaseShell/?lang=en#mobile) or [get the Android ARM64 debug APK](https://jihanuo.github.io/EaseShell/?lang=en&os=android#start) for test devices. Hardware validation is pending.

## Preview limits

- **Clipboard** keeps local originals even after Cut. One ordinary file on a non-production host can upload immediately in Files when its name is free. Turn on **Always confirm drop and paste uploads** in Settings to preview it first.
- **Windows** supports dropping onto an empty local folder area or the desktop. Use the Download button for other destinations. [Two-way drags and cancellation](docs/VALIDATION.md) passed on a single-screen test desktop. Different Explorer layouts and mixed-DPI monitors still need manual checks. Windows file promises expire after 15 minutes and require an active session. Use **Download** for directories or applications that cannot accept virtual files.
- **Folder downloads** skip links and special files and report incomplete transfers. Already completed files remain in place.
- **Resume** a regular file by reconnecting and selecting the same source and destination. Verification rereads the existing prefix. One transfer runs per host.
- **Profiles** live under `%APPDATA%\dev.easeshell.client`. The `--portable` flag keeps the workspace database in `EaseShellData` beside the executable. Saved passwords and passphrases still use Windows Credential Manager. The app backs up the v0.1 database before migration. Copy the old workspace before starting in portable mode. See the [upgrade instructions](CHANGELOG.md).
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
