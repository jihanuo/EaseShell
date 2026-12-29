EaseShell v0.1.0-alpha.2  |  Windows x64
https://github.com/jihanuo/EaseShell

开发预览版，未签名。请先在测试主机试用。
解压整个 ZIP 到可写目录，保留同目录下的 DLL，双击 easeshell.exe。
需要 Microsoft Edge WebView2 Runtime。

添加主机或导入 OpenSSH 配置。可以直接粘贴 alex@server.example:22。
选择密码、私钥或 SSH Agent。首次连接请确认目标。身份变化时会停止连接。
打开文件页后可拖入上传，也可把远端文件拖到 Windows 桌面或资源管理器文件夹空白处。
继续传输需要保持连接。连接中断后请检查目标文件并重新传输。

Ctrl Shift P  命令面板
Ctrl Shift T  新建终端
Ctrl Tab      切换会话
Ctrl S        保存编辑中的文件

默认工作区保存在 %APPDATA%\dev.easeshell.client。
如需把工作区数据库保存在程序旁，使用 easeshell.exe --portable 启动。
此选项仅改变数据库目录。记住的密码和私钥口令仍使用 Windows 凭据管理器。
旧版开发工作区在首次默认启动时复制。旧密码和私钥口令需要重新输入。

Unsigned development preview. Try it on a test host first.
Extract the full ZIP to a writable directory. Keep the DLLs next to easeshell.exe
and start the executable. Microsoft Edge WebView2 Runtime is required.
Choose Settings at the lower left to switch from Simplified Chinese to English.

Add a host or import an OpenSSH config. Paste alex@server.example:22 and
choose a password, private key or SSH Agent. Confirm the destination on first
use. A change to a previously trusted host key stops the connection.
Drop local files into a remote folder to upload. Drag remote files onto an
empty area of the desktop or a File Explorer folder to download. Paused
transfers require the same live connection. After disconnecting, check the
destination before retrying from the start.

Ctrl Shift P  Command palette
Ctrl Shift T  New terminal
Ctrl Tab      Switch tabs
Ctrl S        Save a remote document

The default workspace is in %APPDATA%\dev.easeshell.client.
Run easeshell.exe --portable to keep the database in EaseShellData beside the
executable. This option only relocates the database. Saved passwords and
passphrases still use Windows Credential Manager. Older development profiles
are copied once at normal startup. Enter saved credentials again.

Release notes and feedback
https://github.com/jihanuo/EaseShell/releases
https://github.com/jihanuo/EaseShell/issues

The MIT license covers EaseShell. See THIRD_PARTY_NOTICES.txt for dependencies.
