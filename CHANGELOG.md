# Changelog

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
