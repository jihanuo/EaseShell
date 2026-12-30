# EaseShell 验收记录

## v0.2.2 · Windows x64

安装包 4,106,243 字节，ZIP 5,233,292 字节。导入预览测试覆盖已关联文件名、缺失文件的手选入口、同名跳过与缺省用户名。桌面连接测试使用临时加密 Ed25519 密钥和本地 SSH 服务，解析配置后从 SQLite 取回路径，通过私钥登录并列出 SFTP 目录。

Repeat the encrypted-key login test with `python tests/loopback.py cargo test --locked -p easeshell import::tests -- --include-ignored`. The fixture generates its own key and starts a loopback SSH server. The preview UI is tested separately with `node tests/profiles.mjs`.

## v0.2.1 · Windows x64

安装包 4,079,847 字节，ZIP 5,230,875 字节。同一开发机上使用 scripts/measure-windows.ps1 测试发布 ZIP 解压后的程序，独立工作区、系统热缓存，五次启动分别为 1747、496、445、471、543 ms，中位数 496 ms。单机结果不代表首次安装耗时。安装器与更新签名分开验证，未使用 Authenticode。

Setup is 4.08 MB. Five warm-cache launches of the extracted build on one Windows development machine yielded a median of 496 ms. This excludes installation. [Distribution tests](https://github.com/jihanuo/EaseShell/actions/runs/52655750416).

## v0.2.0-alpha.1 验收记录

[English](#english) · [产品计划与验收标准](V0.2_PRODUCT_AND_DEVELOPMENT.md) · [设置指南](SETTINGS.md) · [更新说明](../CHANGELOG.md) · [下载 Windows x64 预览版](https://github.com/jihanuo/EaseShell/releases/tag/v0.2.0-alpha.1)

**2026-12-30 · Windows x64 开发预览版，未签名。** 此次公开 ZIP 面向开发试用。完整的桌面设备矩阵、Android ARM64 真机、五人首次使用测试和七天试用仍是后续发布条件。其他平台暂不提供安装包。

## 本次验证了哪些操作

| 批次 | 交付范围 | 使用边界 |
| --- | --- | --- |
| E01–E03 | 桌面文件对象、拖入、系统粘贴、终端目标确认和剪贴板变化检查 | 遇到剪切仍复制，保留源。编辑器和文本框保持文本输入。无法识别或不能授权的对象请先保存到本机，再选择上传 |
| E04 | 按空白、单项和多选显示操作。分批展示状态，复制本地成功项，重试失败项 | 已完成文件不会因其他项失败而删除。部分完成或结果待核对时先检查目标 |
| E05 | Windows 资源管理器按需读取 1–256 个远端普通文件。文件栏按 Ctrl+Shift+C 导出，Ctrl+C 只在同一连接内复制 | 保持客户端与会话开启，虚拟文件授权 15 分钟。目录、其他系统和不接收虚拟文件的目标请用「下载到…」或「下载后复制…」 |
| E06 | 目录收藏、最近访问、双栏组合、路径复制和上传后插入路径 | 最近位置仅在连接期间保留。插入前需预览，未知 shell 可复制。不会自动执行命令 |
| E07 | Windows 构建、累计回归、ZIP 复测、负载与空闲测试、使用说明及双语示例 | 仍需下文的设备和试用验收 |

### 分平台证据

[四平台构建与自动化](https://github.com/jihanuo/EaseShell/actions/runs/52578615099)已通过。下表分开记录界面操作、系统接口与设备体验，构建通过仅表示该目标已编译。所有远端回归均使用[隔离的本机 SSH 与 SFTP 测试服务](../tests/loopback.py)和临时目录。

| 环境 | 已验证 | 仍需验证或回退 |
| --- | --- | --- |
| Windows 11 x64 | 原生 WebView2 程序，设置和主机重启保留，登录、重连、终端、分屏、文件与编辑。桌面及资源管理器窗口目标解析和实际下载。OLE 读取、定位、取消及跨进程取回 | 多显示器混合缩放、长时间操作、不同资源管理器布局、外接卷与输入法实机 |
| Windows Server 2022 测试桌面 | [系统剪贴板 → WebView2 → SFTP](https://github.com/jihanuo/EaseShell/actions/runs/52579159731/job/162691218130)。验证含中文与空格的文件名、空文件、OSC 7 目录、取消、重新复制及字节比对。[资源管理器双向拖放与桌面下载](https://github.com/jihanuo/EaseShell/actions/runs/52579159731/job/162691218130)还验证了按需粘出、拖动取消、再次拖出下载、拖入远端子目录，以及带空格名称拖到桌面，文件逐字节一致 | 单屏自动操作。多显示器混合缩放、不同资源管理器版本仍待验收 |
| Ubuntu 24.04 · X11 | [GNOME Files 46.4 与 KDE Dolphin 23.08.5](https://github.com/jihanuo/EaseShell/actions/runs/52578151528/job/162687721000) 在隔离 X11 桌面实际复制、剪切与粘回本地文件夹。逐一比对中文空格名、空文件与嵌套目录，保留原件 | Wayland、沙箱 portal 授权失效、从文件管理器持续拖入。直接从远端拖出和按需粘出未开放 |
| macOS | [Intel 原生测试与 Apple Silicon 交叉编译](https://github.com/jihanuo/EaseShell/actions/runs/52578615099/job/162689332229)，含 AppKit 文件 URL 剪贴板与 SSH/SFTP 回环 | Finder 跨窗口手势、外接卷和两种架构的桌面体验。使用下载后复制，未开放 Finder 延迟文件 |
| Android | [ARM64 调试构建](https://github.com/jihanuo/EaseShell/actions/runs/52578615099/job/162689332143)通过。[API 35 x86_64 模拟器](https://github.com/jihanuo/EaseShell/actions/runs/52579738378/job/162693247349)验证设置分层返回、英文切换后重启保留及切回中文、终端预览、选择与取消、导入主机、SFTP 登录、系统选择文件上传、另存到下载目录和切换终端。上传下载逐字节核对 | ARM64 真机、厂商键盘、从其他应用分享、云盘授权撤销、后台被终止及恢复。使用系统选择器，每次一个普通文件 |

### 工作区与设置

- **F01–F05**　临时连接、目录与双栏收藏、在终端直接下载、键盘选取输出、标签名称与固定状态。覆盖 IPv6、错误地址、折行、中文宽字符和原有输入保留。见[工作区规则](../tests/workspace.test.mjs)与[常用操作](../tests/productivity.mjs)。
- **F06–F08**　显式保存工作区，打开后按需连接。比较当前层文件的名称、时间与大小，属性相同不等于内容一致。子目录搜索经由 SFTP，最多返回 1,000 条，深度上限 8 层，支持停止。见[文件操作](../tests/desktop-actions.mjs)与[核心回环](../crates/ease-core/tests/loopback.rs)。
- **F09–F12**　有 OSC 133 标记时可以按命令定位、复制输出或提醒。OSC 7 只报告目录。片段先预览，参数不持久化。图片上传先确认 PNG 名称和目录。见[常用操作](../tests/productivity.mjs)与[粘贴分流](../tests/exchange.mjs)。
- **设置**　逐页检查桌面 32 项与手机 27 项不同的偏好，另有桌面快捷键参考。测试主题跟随、字体、光标、右键、拖选复制、连接、隐藏文件、同名处理、编辑器、授权失败与提醒跳转。验证写入排队、失败重试、重启、旧库升级和无效值回退。见[界面](../tests/settings.mjs)、[存储](../src-tauri/src/storage.rs)、[范围检查](../src-tauri/src/storage/behavior.rs)与[原生窗口](../tests/window.ps1)。
- **从旧版升级**　用已发布的 v0.1.0-alpha.2 便携版建立独立工作区，在测试库加入虚构主机和非默认偏好，将副本交给 v0.2 便携版升级。主机、置顶、生产标记、语言、字号、主题、密度、分栏比例及并行数一致。迁移后数据库为 v7，保留一份可读的 v5 备份。再次启动能读到新设置，没有重复备份，原工作区文件未变。
- **触控**　手机复用 SSH 与 SFTP 逻辑，页面独立布局。使用触摸模拟检查 320 像素宽、常规竖屏和横屏、可视区域随软键盘改变、返回键、会话复用、单手文件操作及设置控件至少 44 × 44 CSS 像素。见[手机交互](../tests/phone.mjs)。

## T01–T17 核对表

| 项目 | 本次可复现的检查 | 人工或设备待办 |
| --- | --- | --- |
| T01 文件粘贴 | Windows 文件对象、多选、空文件、中文与空格名称，另测嵌套目录往返 | 在各桌面上分别从图标与文件管理器复制 |
| T02 拖放命中 | [拖入位置与反馈](../tests/desktop-actions.mjs)、[系统目标识别](../tests/shell-targets.ps1)、桌面与文件夹实际下载、[资源管理器双向拖动及取消](../tests/explorer.ps1) | 双屏 100% 与 150% 缩放交叉拖动，含窗口移动和取消 |
| T03 终端 | [终端交互](../tests/terminal.mjs)与[文件粘贴](../tests/exchange.mjs)检查 Ctrl+C、Ctrl+V、文本确认、取消及文件不写入 PTY | 中文输入法与 Vim、top 等交互程序组合 |
| T04 目录来源 | 主机不匹配、无目录报告、标签隔离与重连后重新判断 | 远端多层 shell 与跳转场景 |
| T05 竞争状态 | 换标签、剪贴板更替、确认过期、过时回复及失败项重试 | 高频切换系统窗口与持续按键 |
| T06 数据保护 | [目录往返](../src-tauri/src/files.rs)和回环故障注入覆盖特殊文件、不可写子项、重名、空间不足、断线与提交应答丢失 | 外接卷、云占位和各平台授权撤回 |
| T07 上下文菜单 | 单项、多选、快捷键、退出焦点，配合中英界面与主题测试 | 各显示器边缘、系统辅助功能 |
| T08 下载结果 | 仅复制成功副本，失败项单独重试，复制前核对剪贴板是否已变 | 下载文件被其他程序占用或移走 |
| T09 回退 | 纯文本路径不读本机文件，剪切保留原件，无 SFTP 时保留终端 | Wayland portal 失效与平台权限提示 |
| T10 原生传出 | [Windows OLE](../src-tauri/src/exchange/ole.rs)含真实 Shell 目标、跨进程读取和取消。Ctrl+Shift+C 后在资源管理器粘贴成功，上传下载大文件另测 | 大文件按需读取期间退出、目标拒收、不同资源管理器版本 |
| T11 负载 | 见下表，含小文件批量、1 GiB 往返、终端回显与空闲采样 | 多台设备和实际网络条件复测 |
| T12 临时连接 | 地址解析、临时关闭、确认前不写主机记录，工作区排除临时会话 | 系统异常退出和凭据库复核 |
| T13 取回结果 | 折行和中文路径、下载目标、输入不变、焦点回到终端 | 不同终端列宽及全屏程序 |
| T14 对照目录 | 双栏位置恢复、属性差异、切换目录使旧比较失效 | 大目录长时间操作 |
| T15 并行任务 | 标签改名与固定、失败项重试、一次提醒、点击回到批次。通知权限用测试替身检查 | 不同系统的通知中心和免打扰模式 |
| T16 无集成 | 只有明确的命令标记才启用命令相关动作，普通 SSH 可直接使用 | 多种 shell 和复用器组合 |
| T17 图片与文本 | 文件优先、图片与文本选择、取消后无上传、内容不进入终端 | 来自不同截图工具的格式和原生编辑器粘贴 |

## 性能与复现

Windows 11 x64，系统构建 26300，Intel Core i7-14700，28 个逻辑处理器。数据来自同一台开发机。启动与空闲使用发布 ZIP，传输和交互使用自动化测试程序。MB 按十进制计，MiB 按 1,048,576 字节计。

| 指标 | v0.1.0-alpha.2 | v0.2.0-alpha.1 |
| --- | ---: | ---: |
| Windows x64 ZIP | 4,038,546 字节 | 4,226,345 字节 |
| 5 次热缓存启动中位数 | 500 ms | 442 ms |
| 进程树平均私有工作集 | 95.68 MB | 96.40 MB |
| 平均 CPU 占整机 | 0.0115% | 0.0043% |
| SSH 回显 P95，空闲 / 上传时 | 0.377 / 2.198 ms | 0.388 / 1.999 ms |
| 1 GiB 上传 / 下载 | 100.58 / 54.40 MiB/s | 97.41 / 55.18 MiB/s |

- **启动与空闲**　[采样脚本](../scripts/measure-windows.ps1)使用新建的便携工作区。从启动进程计时到「添加主机」可操作。五次为 1820、676、427、431、442 ms。另启动一次，不连接主机，静置 60 秒后每 10 秒采样一次，持续 180 秒。统计主进程及 WebView2 子进程的私有工作集和 CPU。
- **传输**　每组 200 次 PTY 回显。1 GiB 源文件、服务端文件与下载副本逐一核对。100 个生成的小文件所在目录上传 564 ms，两次下载 494 和 466 ms。单次回环结果有波动，本轮上传略慢、下载略快。公网速度另受链路和主机影响。
- **界面**　Edge 中模拟 60 次拖入子目录，进入事件到界面反馈 P95 为 34.3 ms。计时包括两次渲染帧，排除操作系统投递、网络和目录枚举。
- **粘贴一步入队**　用户已复制单个普通文件，焦点在有明确目标的文件栏，主机未标记为生产，文件无重名，且未开启「始终确认拖入和粘贴上传」。终端文件、图片和生产主机始终需要确认。
- **网站**　[双语页面测试](../tests/site.mjs)检查 13 种窗口尺寸、键盘切换、截图放大、演示视频、字幕、语言链接、桌面与手机预览的分享链接、异常选项回退和下载版本。演示使用[示例文件](../examples/README.md)和虚构的主机信息。

复现步骤见[开发说明](../CONTRIBUTING.md)。[Android 系统文件选择器](https://developer.android.com/training/data-storage/shared/documents-files)只在临时文件写完并核对长度后用于另存，应用不直接指定用户文件夹。Windows 累计回归使用 `scripts/dev.ps1 test-v02`，大文件用 `scripts/dev.ps1 test-large`。执行测试前请退出个人会话，使用隔离工作区。系统剪贴板、跨窗口指针和模拟器脚本只在一次性测试环境运行。

## 开放的试用验收

- 至少 5 位自愿参与者首次使用，其中至少 4 位能独立完成「系统复制 → 终端上传 → 文件定位 → 取回结果」。目前尚未收集到样本。
- 安排 7 天日常使用，记录重复确认、失败恢复、卡顿、数据是否一致、哪些步骤需要改用其他工具。见[试用记录表](PILOT.md)。
- 发现误传、删除源、静默覆盖、意外执行命令、暴露凭据或虚假成功时，停止对应场景，保留无敏感信息的复现步骤。见[安全说明](../SECURITY.md)。

## English

This is an unsigned Windows x64 developer preview. The checks cover the native Windows application, SSH and SFTP on loopback, file clipboard integration, a 1 GiB round trip, settings persistence, failure handling, and the bilingual website. The ZIP is 4.23 MB. The median warm startup time was 442 ms across five launches on a Windows 11 desktop with a Core i7-14700. Idle sampling includes WebView2 descendants and runs for three minutes after a one-minute wait.

One-step paste assumes a single regular file, a clear target in Files, a non-production host, no naming conflict and the default confirmation preference. Terminal file uploads always require confirmation. Keep the app and connection open while pasting remote files in Explorer. Use **Download to…** for folders and unsupported targets.

Builds, simulated touch input and interface tests are limited evidence. Mixed-DPI gestures, a seven-day trial, first-use testing, macOS and Linux desktop acceptance, and Android ARM64 hardware remain open. See [settings](SETTINGS.md#english) and [reproduction steps](../CONTRIBUTING.md).
