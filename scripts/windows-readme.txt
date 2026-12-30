EaseShell v0.2.1  |  Windows x64
https://github.com/jihanuo/EaseShell

开发预览版，未签名。请先在测试主机试用。
安装版请退出旧程序后运行 Setup.exe，在系统设置中卸载。默认保留工作区。
便携版请解压整个 ZIP，保留 DLL，使用 easeshell.exe --portable 启动。
设置 → 关于与更新可检查新版。启动检查默认关闭。请先保存文件并断开会话。
需要 Microsoft Edge WebView2 Runtime。

添加主机或导入 OpenSSH 配置。可以直接粘贴 alex@server.example:22。
选择密码、私钥或 SSH Agent。首次连接请确认目标。身份变化时会停止连接。
打开文件页后可拖入上传，也可把远端文件拖到 Windows 桌面或资源管理器文件夹空白处。
继续传输需要保持连接。连接中断后请检查目标文件并重新传输。

复制本地文件后，在终端按 Ctrl+Shift+V，核对主机和目录再上传。Ctrl+C 仍用于中断命令。
在文件栏按 Ctrl+V 粘贴。默认情况下，非生产主机上的普通单文件，无同名项时直接入队。
在文件栏按 Ctrl+C 后，可在同一连接的其他目录粘贴。
要粘贴到 Windows 资源管理器，选中普通文件后按 Ctrl+Shift+C。请保持应用和连接开启。
资源管理器不接受时，改用「下载到…」或「下载后复制…」。剪切只会复制，保留源文件。

Ctrl ,        打开设置，搜索主题、认证方式、光标、上传确认或快捷键
Ctrl K        搜索主机或临时连接
Ctrl Shift P  命令面板
Ctrl Shift T  新建终端
Ctrl Tab      切换会话
Ctrl S        保存编辑中的文件

默认工作区保存在 %APPDATA%\dev.easeshell.client。
如需把工作区数据库保存在程序旁，使用 easeshell.exe --portable 启动。
此选项仅改变数据库目录。记住的密码和私钥口令仍使用 Windows 凭据管理器。
从 v0.1 升级请先退出旧程序，完整解压到新目录。默认工作区自动沿用。
便携模式请先把旧 EaseShellData 复制到新版程序旁，再用 --portable 启动。
升级时会在本地备份原数据库。使用更早的旧名称开发版时，需重新输入凭据。

Unsigned development preview. Try it on a test host first.
Close the old app and run Setup.exe. Uninstall from Windows Settings.
For ZIP, extract all files and start easeshell.exe --portable.
Use Settings > About & updates to check for updates. Startup checks are opt-in.
Microsoft Edge WebView2 Runtime is required.
Choose Settings at the lower left to switch from Simplified Chinese to English.

Add a host or import an OpenSSH config. Paste alex@server.example:22 and
choose a password, private key or SSH Agent. Confirm the destination on first
use. A change to a previously trusted host key stops the connection.
Drop local files into a remote folder to upload. Drag remote files onto an
empty area of the desktop or a File Explorer folder to download. Paused
transfers require the same live connection. After disconnecting, check the
destination before retrying from the start.

Copy local files and press Ctrl+Shift+V in the terminal. Check the host and
folder before uploading. Ctrl+C still interrupts the foreground program.
In Files, Ctrl+V normally queues a single regular file immediately on a non-production
host if the destination name is free. Cut is treated as copy.
Ctrl+C copies within the current connection. Use Ctrl+Shift+C on regular
files to paste in Windows File Explorer. Keep the app and connection open.
If the destination refuses the paste, download to a local folder instead.

Ctrl ,        Settings, theme preview, connection and upload preferences
Ctrl K        Find a host or connect once
Ctrl Shift P  Command palette
Ctrl Shift T  New terminal
Ctrl Tab      Switch tabs
Ctrl S        Save a remote document

The default workspace is in %APPDATA%\dev.easeshell.client.
Run easeshell.exe --portable to keep the database in EaseShellData beside the
executable. This option only relocates the database. Saved passwords and
passphrases still use Windows Credential Manager. Before updating from v0.1,
quit the app and extract the new ZIP to a fresh folder. Default profiles carry
over. For portable mode copy EaseShellData before starting with --portable.
Upgrading backs up the old database locally. Profiles imported from builds
using the previous app name need their credentials entered again.

Release notes and feedback
https://github.com/jihanuo/EaseShell/releases
https://github.com/jihanuo/EaseShell/issues

The MIT license covers EaseShell. See THIRD_PARTY_NOTICES.txt for dependencies.
