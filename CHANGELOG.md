# Changelog

## EaseShell v0.3.0 · Windows x64 预览版

首次安装选 **Setup.exe**，便携使用选 **ZIP**。升级前请先保存编辑内容并退出旧版。

- 底栏实时显示 CPU、内存、网络及可用的 GPU 使用率。点击查看磁盘和进程。
- 已配置的主机可直接登录。支持独立窗口、分栏同步浏览和继续上次工作。
- 断线后重新选择同一普通文件和目标目录，核对已有部分后继续上传或下载。核对会读取已有数据。
- 远程编辑可选本机草稿，冲突时可查看远端版本。请仅为适合保存在本机的内容开启草稿。
- 先登录跳板机，再右键目标主机选择连接路径。每条连接支持一项本地回环 TCP 转发。
- Ctrl+Shift+P 打开命令面板，可迁移主机基本配置或预览 tmux 命令。密钥和 Agent 需在新设备重新关联。

**Windows x64 developer preview** · Setup and portable ZIP. This release adds live host metrics, verified transfer recovery, linked folder navigation, workspace restore, optional local drafts, jump hosts and local forwarding. Reconnect and select the same source and destination to resume a regular file. Verification rereads the saved portion.

应用内更新使用签名校验。Windows 安装包尚无 Authenticode 签名。The installer is signed for the in-app updater and has no Windows Authenticode certificate.

## [0.2.2](https://github.com/jihanuo/EaseShell/releases/tag/v0.2.2) · 2026-12-30

**Windows x64 预览版 · [下载安装版](https://github.com/jihanuo/EaseShell/releases/download/v0.2.2/EaseShell-v0.2.2-windows-x64-Setup.exe) · [免安装 ZIP](https://github.com/jihanuo/EaseShell/releases/download/v0.2.2/EaseShell-v0.2.2-windows-x64.zip)**

- 选择「导入 SSH 配置」，核对主机和私钥文件名。桌面版支持首个 IdentityFile 的本地绝对路径或 ~/ 路径。找不到文件时，连接时再选择。加密私钥仍需口令。
- 精简中英文导入、恢复工作区、重连、传输和设置提示。修复 MSVC 自动打包。
- v0.2.1 安装版可从「设置 → 关于与更新」升级。请先保存工作并关闭会话。ZIP 用户请完整解压到新目录，便携模式请备份并复制 EaseShellData。
- 更新包已签名，安装程序暂无 Windows Authenticode 签名。

**Windows x64 preview · [Setup](https://github.com/jihanuo/EaseShell/releases/download/v0.2.2/EaseShell-v0.2.2-windows-x64-Setup.exe) · [ZIP](https://github.com/jihanuo/EaseShell/releases/download/v0.2.2/EaseShell-v0.2.2-windows-x64.zip)**

Import OpenSSH hosts with their first local IdentityFile (absolute or ~/ path). Review the filename in the preview. Choose a missing key when connecting. This release also simplifies desktop prompts and fixes MSVC packaging. Save your work and close sessions before updating via Settings → About & Updates. ZIP users should extract to a new folder and copy their backed-up EaseShellData for portable mode. Signed update, no Authenticode certificate.

## [0.2.1](https://github.com/jihanuo/EaseShell/releases/tag/v0.2.1) · 2026-12-30

**Windows x64 开发预览版 · [下载安装包](https://github.com/jihanuo/EaseShell/releases/download/v0.2.1/EaseShell-v0.2.1-windows-x64-Setup.exe) · [免安装 ZIP](https://github.com/jihanuo/EaseShell/releases/download/v0.2.1/EaseShell-v0.2.1-windows-x64.zip)**

- 双击 Setup 为当前用户安装，可选择目录、快捷方式和 PATH。升级前请保存编辑、结束传输并退出旧版。默认工作区沿用原位置，卸载默认保留数据。
- 在「设置 → 关于与更新」手动检查版本，也可开启启动检查。安装版更新会验证签名。ZIP 用户请完整解压到新目录，使用 `--portable` 时请先备份并复制 EaseShellData，工作区不会自动合并。
- 暂无 Windows Authenticode 签名，系统可能显示未知发布者。请核对 SHA256SUMS.txt。更新签名仅供应用验证。

**Windows x64 preview · [Setup](https://github.com/jihanuo/EaseShell/releases/download/v0.2.1/EaseShell-v0.2.1-windows-x64-Setup.exe) · [ZIP](https://github.com/jihanuo/EaseShell/releases/download/v0.2.1/EaseShell-v0.2.1-windows-x64.zip)**

Close the old app before installing. Setup installs for your account and keeps the default workspace on upgrade and uninstall. Check for updates in Settings or opt in to checks at launch. Installed copies verify signed updates. For ZIP upgrades, extract to a new folder and copy your backed-up EaseShellData if using `--portable`. No Authenticode certificate is included. Windows may show an unknown publisher.

## [0.2.0-alpha.1](https://github.com/jihanuo/EaseShell/releases/tag/v0.2.0-alpha.1) · 2026-12-30

Windows x64 developer preview. [Download and update](README.md) · [Settings](docs/SETTINGS.md#english) · [Test coverage](docs/VALIDATION.md#english)

- Copy files in File Explorer and paste into Files or a terminal. Terminal uploads always ask for a destination. Cut keeps the local originals. Review images as PNG before uploading.
- Choose **Copy to File Explorer** for regular remote files, then paste in Windows while the connection is open. For folders, use **Download to…**. Retry failed items or copy completed downloads.
- Open Settings with **Ctrl+,** to search in English or Chinese. Preview the terminal while changing its font, line height, palette and cursor. Customize new connections, file lists, transfers and editing. Reset one page at a time.
- Connect once without saving a host. Name and pin tabs, save workspace layouts, bookmark folder pairs, compare file metadata and search subfolders over SFTP.
- Select visible paths, download from a terminal and preview snippets before inserting. Command navigation and alerts require shell integration.
- The Android interface has dedicated touch navigation, a terminal key row and system file pickers. Android, macOS and Linux downloads await hardware validation.

The ZIP is unsigned and requires WebView2. Exit the previous build before extracting into a fresh folder. Normal startup reuses the workspace and backs up the database before migrating. For portable use, copy your existing `EaseShellData` to the new folder before starting with `--portable`. Keep the previous version and its own data together for rollback.

### 中文

本次开放 **Windows x64 开发预览版**。[设置指南](docs/SETTINGS.md) · [分平台验收](docs/VALIDATION.md) · [文件往返示例](examples/README.md)

- 从资源管理器复制文件，回到文件栏或终端直接粘贴。终端会先确认上传目标。剪切保留原件，截图可预览后按 PNG 上传。
- 选中远端普通文件按 **Ctrl+Shift+C**，保持连接就能在资源管理器粘贴。文件夹可用「下载到…」。支持单独重试失败项和复制成功的本地副本。
- 按 **Ctrl+,** 打开设置。中英文均可搜索，预览终端外观，调整连接、文件、传输与编辑习惯，按页面恢复默认值。
- 支持临时连接、标签改名和固定、保存工作区、双栏收藏、文件属性比较与子目录搜索。可以从终端取回文件，插入片段前先预览。命令跳转与完成提醒依赖终端集成。
- Android 独立设计了触控导航、终端扩展键与系统文件选择流程。Android、macOS 和 Linux 仍待设备验收。

本版未签名，需要 WebView2。先退出旧版，再将整个 ZIP 解压到新目录。默认工作区会先备份数据库再迁移。便携模式请先复制原来的 `EaseShellData`，再用 `--portable` 启动。回退时使用旧版和对应的旧数据副本。

## [0.1.0-alpha.2](https://github.com/jihanuo/EaseShell/releases/tag/v0.1.0-alpha.2) · 2026-12-29

Use this build for folder downloads. The first preview could treat links inside a remote folder as ordinary files.

- Resolve file types consistently in the file list, folder traversal and download checks. A symbolic link or special file stops the task. Completed items stay in the destination.
- Test retry after a child item is denied, migration of pinned profiles, and manual sign-in when stored credentials are unavailable.
- Update by closing EaseShell and extracting the entire ZIP to a new folder. Default profiles carry over. If using `--portable`, copy the existing `EaseShellData` folder after the old app exits and before the first launch.

建议将首个开发预览版升级到此版本。修复了下载目录时可能将符号链接当作普通文件的问题。遇到不支持的链接或特殊文件，传输会停止，已完成的文件会保留。补测了子项无权限后的重试、置顶主机迁移与凭据不可用时手动登录。

请先退出旧程序，再完整解压新版。默认工作区自动沿用。使用 `--portable` 的用户请在首次启动新版前，把旧目录中的 `EaseShellData` 复制到新程序旁。

## [0.1.0-alpha.1](https://github.com/jihanuo/EaseShell/releases/tag/v0.1.0-alpha.1) · 2026-12-29

First public Windows x64 developer preview.

- Save or import hosts. Paste an SSH destination. Connect with a password, a private key or a selected SSH Agent identity.
- Open two terminals, a terminal alongside files, or two remote folders. Keep the same SSH connection while switching views.
- Drag files in or out, queue folders and inspect conflict choices. Pause and verify transferred data when resuming on the same connection.
- Edit text files up to 1 MiB with search, replacement, encoding selection and remote-change checks.
- Choose English or Simplified Chinese, adjust text size and browse ten terminal themes.
- Launch with `--portable` to keep the workspace database in the application folder.

Unsigned ZIP. Requires Microsoft Edge WebView2 Runtime. There is no reconnect-based resume. Check the destination after an interrupted transfer. Physical drag gestures and ongoing daily-use testing are still pending.

首个公开版本面向 Windows x64。包含三种认证方式、SSH 配置导入、双终端分屏、终端与文件联动、双栏管理、拖放传输与远程编辑。程序未签名。继续传输需要保持当前连接。真实拖放手势、长期试用和其他平台仍需验收。
