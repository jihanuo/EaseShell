<p align="center">
  <img src="src-tauri/icons/icon.png" width="74" height="74" alt="">
</p>

<h1 align="center">EaseShell</h1>

<p align="center"><strong>轻量、快速、方便的 SSH 终端与可视化 SFTP 文件管理器</strong></p>

<p align="center">
  <a href="https://github.com/jihanuo/EaseShell/releases/download/v0.3.0/EaseShell-v0.3.0-windows-x64-Setup.exe">下载 Windows x64 版</a> ·
  <a href="https://jihanuo.github.io/EaseShell/">官网</a> ·
  <a href="https://github.com/jihanuo/EaseShell/releases/tag/v0.3.0">版本说明</a> ·
  <a href="README.md">English</a>
</p>

![EaseShell 深色工作区，左侧 SSH 终端，右侧 SFTP 文件列表](site/images/workspace-zh.png)

在资源管理器复制文件，回到 SSH 终端粘贴，确认目录就能上传。命令写到一半也能继续。终端和文件共用一个连接，双击远程配置就能改，结果可以拖回桌面。

**v0.3.0 · Windows x64 开发预览版 · 安装包 4.15 MB · MIT**
Windows 安装包尚未签名。[下载其他平台测试版](https://jihanuo.github.io/EaseShell/#start) · Ubuntu 24.04 x64、macOS（Apple Silicon / Intel）和 Android ARM64 调试版。[查看测试范围](https://github.com/jihanuo/EaseShell/releases/tag/v0.3.0-platform.1)。

**v0.3.0 新增**　底栏实时监控、断线续传、工作区恢复、可选本机草稿和双栏同步浏览。右键主机可通过已连接的跳板机登录，或启动本地端口转发。按 Ctrl+Shift+P 搜索「迁移主机配置」或 tmux。

## 第一次连接

1. [下载安装版](https://github.com/jihanuo/EaseShell/releases/download/v0.3.0/EaseShell-v0.3.0-windows-x64-Setup.exe)，按向导为当前用户安装。也可完整解压 [ZIP](https://github.com/jihanuo/EaseShell/releases/download/v0.3.0/EaseShell-v0.3.0-windows-x64.zip)，运行 `easeshell.exe`。升级前请退出旧版，详见[版本说明](CHANGELOG.md)。
2. 点击「添加主机」，直接粘贴类似 `alex@server.example:22` 的地址，或在「导入 SSH 配置」中预览并选择已有主机。
3. 选择密码、私钥文件或 SSH Agent 中的一把密钥。首次连接核对目标，确认信任后连接。后续发现主机身份变化时会停止连接。
4. 点击「终端与文件分屏」。在电脑上复制文件，回到终端按 **Ctrl+Shift+V**。确认主机和目录，再点上传。
5. 在右侧选中生成的文件，点击「下载到…」。也可以选中普通文件，按 **Ctrl+Shift+C**，保持连接，在资源管理器粘贴。

[观看 26 秒演示](https://jihanuo.github.io/EaseShell/#demo) · [用示例文件体验](examples/README.md) · [查看验收记录](docs/VALIDATION.md)

| 工作区 | 常用操作 |
| --- | --- |
| 主机 | 分组、置顶、复制配置、导入静态 OpenSSH 配置，或用 Ctrl+K 临时连接 |
| 终端 | 并排使用两个独立终端，查找输出，多行粘贴确认，切换 [10 套配色](docs/PALETTES.md) |
| 文件 | 跟随终端报告的目录，收藏双栏组合，比较两边文件属性，搜索子目录和修改权限 |
| 传输 | 拖入、粘贴文件或截图，选择同名处理方式，批量重试失败项，复制下载成功项 |
| 编辑 | 查找和替换，选择编码与换行符。远端文件变化时阻止覆盖，并保留当前草稿 |
| 会话 | 标签改名和固定，按需恢复工作区，预览常用片段后插入终端 |
| [设置](docs/SETTINGS.md) | 搜索 32 项桌面偏好，预览光标和字体，调整连接超时或开启拖入和粘贴前确认 |

| 终端粘贴上传 | 个性化终端 |
| --- | --- |
| [![确认目录](site/images/paste-zh.png)](site/images/paste-zh.png) | [![终端设置](site/images/settings-zh.png)](docs/SETTINGS.md) |

| 双栏文件管理 | 远程编辑 |
| --- | --- |
| [![双栏浏览](site/images/files-zh.png)](site/images/files-zh.png) | [![远程编辑与查找替换](site/images/editor-zh.png)](site/images/editor-zh.png) |

[连接界面](site/images/connect-zh.png)和工作区截图均由应用界面生成。演示主机、文件和终端输出为虚构数据。

## 快捷键

| 快捷键 | 操作 |
| --- | --- |
| Ctrl + , | 打开设置 |
| Ctrl + K | 搜索主机或临时连接 |
| Ctrl + Shift + P | 搜索操作、标签或主机 |
| Ctrl + Shift + T | 在当前连接新建终端 |
| Ctrl + Tab / Ctrl + Shift + Tab | 切换到下一个或上一个标签 |
| Ctrl + Shift + Page Up / Page Down | 调整当前标签顺序 |
| Ctrl + Shift + C / V / F | 复制、粘贴或搜索终端内容 |
| 文件区 Ctrl + V | 粘贴本地文件上传，或粘贴同一连接中复制的远程文件 |
| 文件区 Ctrl + C | 在当前连接内复制 |
| 文件区 Ctrl + Shift + C | 将远程普通文件复制到 Windows 资源管理器 |
| Ctrl + L | 在文件页输入路径 |
| Ctrl + F / H / S | 在编辑器中查找、替换或保存 |

## 手机体验

点主机名进入终端，点文件夹浏览目录。长按多选文件，上传和保存使用系统文件选择器。[查看手机界面](https://jihanuo.github.io/EaseShell/#mobile) · [Android ARM64 调试版](https://jihanuo.github.io/EaseShell/?os=android#start)仅供测试设备使用，真机验收仍在进行中。

## 预览版边界

- **粘贴上传**　剪切只作复制，源文件会保留。普通主机的无冲突单个文件可直接入队。希望每次都先确认，可在「设置 → 传输」中开启。
- **远端粘出**　Windows 虚拟文件需要保留应用和会话，15 分钟后过期。文件夹或无法接收的目标请改用「下载到…」。
- **拖出下载**　支持 Windows 本地桌面和资源管理器文件夹空白处。其他位置请使用下载按钮。单屏测试桌面已通过[双向拖放与取消](docs/VALIDATION.md)。不同布局与混合缩放多屏仍待人工验收。
- **目录下载**　跳过符号链接和特殊文件，并提示未完成的任务。已完成的文件会保留。
- **断线续传**　重新连接并选择同一普通文件和目标目录。已有部分需要重新读取核对，匹配后继续传输。每台主机同时传输一个任务。
- **本地数据**　工作区默认保存在 `%APPDATA%\dev.easeshell.client`。使用 `easeshell.exe --portable` 后，数据库放在程序旁的 `EaseShellData`。选择记住的密码和口令仍在 Windows 凭据管理器中。从 v0.1 升级会先备份原库，再迁移主机与偏好。便携模式请先复制原工作区。见[升级说明](CHANGELOG.md)。
- **身份核对**　首次连接确认目标，窗口不展示公钥指纹。出现身份变化请先向主机管理员核实。导入时核对主机旁的密钥文件名。桌面版关联首个 `IdentityFile`（绝对路径或 `~/` 路径），连接时读取，导入时找不到文件则在连接时选择。详见[安全说明](SECURITY.md)。

## 源码构建

准备 [Tauri 构建环境](https://v2.tauri.app/start/prerequisites/)、Node.js 22.24 和 Rust 1.98.1。界面采用 Vue 3、TypeScript 与 xterm.js，桌面端采用 Tauri 2、Rust、russh 和 SQLite。

```powershell
npm.cmd ci --ignore-scripts
npm.cmd run build
cargo build --locked -p easeshell --features custom-protocol
```

[开发与回归](CONTRIBUTING.md) · [示例任务](examples/README.md) · [路线图](ROADMAP.md) · [版本记录](CHANGELOG.md) · [问题反馈](https://github.com/jihanuo/EaseShell/issues)

自有代码使用 [MIT 许可](LICENSE)。发布压缩包包含第三方声明。
