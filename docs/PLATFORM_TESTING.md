# EaseShell 跨平台验证

在仓库根目录执行以下命令。需要 Node.js 22 和已登录、具有工作流执行权限的 GitHub CLI。命令会在 GitHub 上验证 main 分支，打印每个任务的网址，等待完成并用退出码报告结果。可追加 `-- --dry-run` 检查分派参数。未提交的本地代码请先运行 `npm run check`、`npm run build` 和 `cargo test --workspace`。

| 命令 | 覆盖范围 |
|---|---|
| `npm run test:windows` | Windows 前端、原生窗口与 SSH 回环 |
| `npm run test:linux` | Ubuntu 24.04、X11、GNOME Files、Dolphin |
| `npm run test:macos` | Intel、Apple Silicon 原生运行器，AppKit 剪贴板及 SSH |
| `npm run test:android` | ARM64 APK 构建及 API 35 x86_64 模拟器 |
| `npm run test:all` | 全部平台、Linux 文件管理器和 Android 模拟器 |

## 本地 Windows 工作站

1. 用管理员 PowerShell 运行 `./scripts/platform-host.ps1 -Stage Features`。脚本使用 Windows 组件管理器，保留重启时机给当前用户。保存工作并重启后再配置后续环境。
2. 安装 Microsoft.WSL 后在普通账户运行 `./scripts/platform-host.ps1 -Stage WSL`。优先校验并导入同目录的 ubuntu-24.04.5-wsl-amd64.wsl，否则在线安装。脚本会为 Ubuntu-24.04 安装 WebKitGTK、编译工具和 Python 等依赖。导入版默认使用 root，请创建普通 Linux 用户后在其主目录检出代码，安装 Rust 和 Node，再运行 `npm ci` 和 `npm run tauri dev`。
3. 在 D 盘 VirtualMachines 下的 EaseShell 文件夹准备 Ubuntu Desktop 24.04.5.1 amd64 ISO。管理员运行 `./scripts/platform-host.ps1 -Stage Desktop`。脚本校验镜像、创建 4 核 6 GB 内存和 80 GB 动态磁盘的第二代虚拟机。用 Hyper-V 管理器连接，完成 Ubuntu 安装并弹出安装镜像。
4. 安装 Android Studio 和 Android SDK Command-line Tools，设置 JAVA_HOME 指向 Studio 的 jbr 目录。在 SDK Manager 中确认许可后运行 `./scripts/platform-host.ps1 -Stage Android`。从 Device Manager 启动 EaseShell35。x86_64 模拟器需使用 x86_64 APK，ARM64 APK 用于 ARM64 设备。

模拟器工作流会保存 `android-x86_64-emulator`。下载解压后通过 `adb devices` 确认目标模拟器序列号，再运行 `adb -s <序列号> install -t <APK路径>`。自动化文件操作仅在 CI 临时设备中执行。

## 手工验收

- Windows、Finder、GNOME Files、Dolphin 分别验证有空格和中文名称的文件、空文件、复制粘贴、拖入、下载、取消、同名冲突、断网、切换窗口和输入法。分别记录 X11 与 Wayland 的结果。
- Android 验证软键盘、粘贴、文件选择、分享、授权撤销、切后台和重启后恢复。真机与模拟器分开记录。
- macOS 两种架构分别验证首次启动、Gatekeeper、快捷键与 Finder。临时签名只支持开发测试，正式版另需 Developer ID 和公证。
- 发布时记录源提交、每个平台的任务编号、安装包校验值、实际测试过的环境与已知限制。
