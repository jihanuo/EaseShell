<p align="center">
  <img src="src-tauri/icons/icon.png" width="74" height="74" alt="">
</p>

<h1 align="center">EaseShell</h1>

<p align="center"><strong>轻量、快速、方便的 SSH 终端与可视化 SFTP 文件管理器</strong></p>

<p align="center">
  <a href="https://github.com/jihanuo/EaseShell/releases/download/v0.1.0-alpha.2/EaseShell-v0.1.0-alpha.2-windows-x64.zip">下载 Windows x64 版</a> ·
  <a href="https://jihanuo.github.io/EaseShell/">官网</a> ·
  <a href="https://github.com/jihanuo/EaseShell/releases/tag/v0.1.0-alpha.2">版本说明</a> ·
  <a href="README.md">English</a>
</p>

![EaseShell 深色工作区，左侧 SSH 终端，右侧 SFTP 文件列表](site/images/workspace-zh.png)

在同一个 SSH 连接里打开终端和文件列表。把项目目录拖进去，切到终端运行命令，再将结果拖回桌面。改一行配置时，双击远程文件就能直接编辑。

**v0.1.0-alpha.2 · Windows x64 开发预览版 · ZIP 约 4.04 MB · MIT**
程序尚未签名，建议先在测试主机上试用。macOS、Linux 桌面和 Android 客户端待实机验收。

## 第一次连接

1. [下载压缩包](https://github.com/jihanuo/EaseShell/releases/download/v0.1.0-alpha.2/EaseShell-v0.1.0-alpha.2-windows-x64.zip)，完整解压，保留同目录的 DLL，运行 `easeshell.exe`。运行需要 [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)。
2. 点击「添加主机」，直接粘贴类似 `alex@server.example:22` 的地址，或在「导入 SSH 配置」中预览并选择已有主机。
3. 选择密码、私钥文件或 SSH Agent 中的一把密钥。首次连接核对目标，确认信任后连接。后续发现主机身份变化时会停止连接。
4. 点击「终端与文件分屏」，拖入文件或目录即可准备上传。要下载时，把远端项目拖到桌面或资源管理器当前文件夹的空白处，确认目标。

| 工作区 | 常用操作 |
| --- | --- |
| 主机 | 分组、置顶、复制配置、搜索地址与用户名、重新打开常用连接 |
| 终端 | 并排使用两个独立终端，查找输出，多行粘贴确认，切换 [10 套配色](docs/PALETTES.md) |
| 文件 | 跟随终端报告的 OSC 7 目录，双栏浏览、复制、移动、重命名和修改权限 |
| 传输 | 文件与目录排队，1–3 台主机并行，暂停后核对已传内容再继续 |
| 编辑 | 查找和替换，选择编码与换行符。远端文件变化时阻止覆盖，并保留当前草稿 |

| 双栏文件管理 | 远程编辑 |
| --- | --- |
| [![双栏浏览](site/images/files-zh.png)](site/images/files-zh.png) | [![远程编辑与查找替换](site/images/editor-zh.png)](site/images/editor-zh.png) |

[连接界面](site/images/connect-zh.png)和工作区截图均由应用界面生成。演示主机、文件和终端输出为虚构数据。

## 快捷键

| 快捷键 | 操作 |
| --- | --- |
| Ctrl + Shift + P | 搜索操作、标签或主机 |
| Ctrl + Shift + T | 在当前连接新建终端 |
| Ctrl + Tab / Ctrl + Shift + Tab | 切换到下一个或上一个标签 |
| Ctrl + Shift + Page Up / Page Down | 调整当前标签顺序 |
| Ctrl + Shift + C / V / F | 复制、粘贴或搜索终端内容 |
| Ctrl + L | 在文件页输入路径 |
| Ctrl + F / H / S | 在编辑器中查找、替换或保存 |

左下角「设置」可切换简体中文与 English，并分别调节界面和终端字号。重启后保留偏好与分栏比例，不自动连接服务器。

## 预览版边界

- **拖出下载**　支持 Windows 本地桌面和资源管理器文件夹空白处。其他位置请使用下载按钮。不同资源管理器布局下的连续鼠标手势仍待人工验收。
- **目录下载**　遇到符号链接或特殊文件会停止当前任务，已完成的文件会保留。使用首个预览版的用户请先[升级至 alpha.2](CHANGELOG.md)。
- **暂停继续**　需要保持本次连接。断线后请核对目标文件并从头重试。每台主机同时传输一个任务。
- **本地数据**　工作区默认保存在 `%APPDATA%\dev.easeshell.client`。使用 `easeshell.exe --portable` 后，数据库放在程序旁的 `EaseShellData`。选择记住的密码和口令仍在 Windows 凭据管理器中。首次默认启动会复制旧开发版的工作区，旧凭据需重新输入。
- **身份核对**　首次连接确认目标，窗口不展示公钥指纹。出现身份变化请先向主机管理员核实。导入静态 SSH 配置不会执行命令或读取私钥内容。详见[安全说明](SECURITY.md)。

## 源码构建

准备 [Tauri 构建环境](https://v2.tauri.app/start/prerequisites/)、Node.js 22.24 和 Rust 1.98.1。界面采用 Vue 3、TypeScript 与 xterm.js，桌面端采用 Tauri 2、Rust、russh 和 SQLite。

```powershell
npm.cmd ci --ignore-scripts
npm.cmd run build
cargo build --locked -p easeshell --features custom-protocol
```

[开发与回归](CONTRIBUTING.md) · [示例任务](examples/README.md) · [路线图](ROADMAP.md) · [版本记录](CHANGELOG.md) · [问题反馈](https://github.com/jihanuo/EaseShell/issues)

自有代码使用 [MIT 许可](LICENSE)。发布压缩包包含第三方声明。
