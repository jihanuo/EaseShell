# EaseShell 设置指南

## 关于与更新 · Windows x64

打开「设置 → 关于与更新」查看版本、发行说明与反馈入口。可手动检查或开启启动检查。安装版更新会验证签名，请保存文件并关闭所有会话再安装。ZIP 请从 GitHub 手动下载。卸载默认保留配置，可选清理只涉及工作区数据库及其备份，Windows 凭据需单独管理。

Under Settings, open About & Updates to check manually or enable launch checks. Save your work and close sessions before applying a signed update. ZIP users can download the next build from GitHub. Uninstall keeps your profile by default. Optional cleanup covers workspace databases and backups only. Manage Windows credentials separately.

[English](#english) · [桌面设置预览](https://jihanuo.github.io/EaseShell/?scene=settings#workspace) · [手机设置预览](https://jihanuo.github.io/EaseShell/?phone=settings#mobile) · [v0.2 开发计划](V0.2_PRODUCT_AND_DEVELOPMENT.md) · [验收记录](VALIDATION.md)

单击侧栏齿轮，或按 **Ctrl+,**（macOS 为 **⌘,**）打开设置。侧栏折叠时可用快捷键或命令面板。按 **Ctrl+F** 搜索设置，中文、英文或选项名都能找到对应控件。按 Esc 先清空搜索或取消重置，再按一次回到原工作区。

![终端设置与实时预览](../site/images/settings-zh.png)

## 常用场景

| 我想做的事 | 在哪里设置 | 何时生效 |
| --- | --- | --- |
| 双击主机就看到目录 | 连接与会话 → 连接后打开 → 文件 | 下次打开主机。旁边的快捷按钮相应换成终端 |
| 新主机默认用私钥 | 连接与会话 → 默认认证方式 → 私钥 | 新建主机和临时连接，已有主机保留原设置 |
| 适应慢网络 | 连接与会话 → 连接超时，选择 30 或 60 秒 | 下次建立 SSH 连接。文件读写超时独立控制 |
| 控制空闲连接的心跳 | 连接与会话 → 保活间隔 | 下次连接。保活无法恢复断开的会话 |
| 放大命令行，保留原界面大小 | 通用 → 终端字号，或终端 → 终端字号 | 所有打开的终端，与界面字号独立 |
| 习惯右键粘贴 | 终端 → 右键操作 → 粘贴 | 桌面端立即生效。Shift + 右键仍能打开菜单，多行文本仍需确认 |
| 总能看见 .env 等隐藏项 | 文件管理 → 默认显示隐藏文件 | 新打开的文件面板。已有面板保留各自的选择 |
| 每次上传都先看目标 | 传输 → 始终确认拖入和粘贴上传 | 下次拖入或粘贴。生产主机、终端文件粘贴和图片始终需要确认 |
| 不希望意外覆盖文件 | 传输 → 同名文件默认处理 | 可选保留两份或跳过。每次冲突都可在传输前重新选 |
| 读长行配置 | 编辑器 → 自动换行 | 下次打开文件。仅改变显示，保存时保留原换行符 |
| 手机上更快输入路径 | 终端 → 终端扩展键 → 符号优先 | 当前及后续终端。也可只保留常用键或隐藏扩展键 |

## 范围与默认值

| 分类 | 初始设置 |
| --- | --- |
| 通用 | 深色、简体中文、界面 15 px、终端 16 px、桌面标准密度 |
| 连接与会话 | 打开终端、密码登录、连接超时 15 秒、每 15 秒保活 |
| 终端 | 配色跟随应用、自动选择等宽字体、114% 行高、闪烁方块、10,000 行回滚、输入时滚到底部。桌面右键打开菜单，选中即复制关闭 |
| 文件管理 | 新面板按名称升序，隐藏点文件，目录优先，自动换算大小，使用本地时间。桌面最近目录仅在连接期间保留 |
| 传输 | 最多两台主机并行，同一主机串行，同名保留两份。普通主机上无冲突、符合快速上传条件的单个文件可直接上传。默认关闭桌面通知 |
| 编辑器 | 字号跟随界面，制表符宽度 4，不自动换行，查找区分大小写 |
| 快捷键 | 桌面端可搜索当前平台的键位说明。终端保留 Ctrl+C 的中断语义 |

桌面有 **32 项**可配置偏好，手机有 **27 项**。同一设置出现在多个入口时只计一次。快捷键页提供查阅，未提供重映射。手机从底栏「设置」进入，首屏可直接切换外观和语言，系统返回键逐层返回。手机没有桌面右键、桌面通知和 SSH Agent 的选项。

<img src="../site/images/phone-settings-zh.png" alt="Android 终端设置" width="300" />

### 数据与恢复

- 设置即时应用并按顺序写入本机 SQLite。写入失败时显示重试入口。升级旧数据库会先在本地建立副本，再迁移设置。
- 设置项旁的小圆点表示已修改的选项。恢复本页默认值需要确认，只影响该页涉及的设置。通用与终端共用同一项终端字号。
- 降低回滚行数会丢弃超过上限的历史输出。选中即复制会替换系统剪贴板，默认关闭。
- 凭据、剪贴板内容、终端输出与最近浏览的目录不会写入偏好。主机、信任记录、显式收藏、片段与工作区有独立的保存方式，详见[数据说明](../SECURITY.md)。

## 设计依据

| 参考 | 采用的做法 |
| --- | --- |
| [Windows Terminal 外观](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/profile-appearance)和[交互](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/interaction) | 分开界面主题与终端外观，光标、字体和复制行为可以单独调整 |
| [Tabby 终端默认配置](https://github.com/Eugeny/tabby/blob/master/tabby-terminal/src/config.ts) | 回滚行数有界，右键默认保留菜单，选中文字后自动复制由用户开启 |
| [WinSCP 文件面板](https://winscp.net/eng/docs/ui_pref_panels)、[传输](https://winscp.net/eng/docs/ui_pref_transfer)和[连接](https://winscp.net/eng/docs/ui_login_connection) | 文件显示和传输冲突分开设置，超时与保活在下一次连接使用 |
| [Termius Android](https://www.termius.com/free-ssh-client-for-android)及[移动端文件管理](https://www.termius.com/blog/rethinking-sftp-for-mobile) | 手机上的键盘和文件操作独立设计，保留大触控目标和系统返回逻辑 |

## English

Open **Settings** from the sidebar, press **Ctrl+,** or use **⌘,** on macOS. Search in either language. Settings apply on this device and save automatically. If saving fails, use **Retry**. Resetting a page requires confirmation and keeps your hosts, workspaces and files.

| Page | Useful choices |
| --- | --- |
| General | Dark, light or system theme, language, separate interface and terminal sizes, desktop density |
| Connections | Open a terminal or files by default. Choose authentication for new hosts, the SSH connection timeout and the keepalive interval |
| Terminal | Preview the palette, font, line height and cursor. Set scrollback and mouse behavior. On mobile, change the extra key row |
| File manager | Choose the initial sort and dotfile visibility for new panels, folders first, byte counts, time zone and session-only recent folders |
| Transfers | Run one to three hosts concurrently, choose keep both or skip, always confirm drops and pastes, or opt in to desktop alerts |
| Editor | Font size, tab width, visual wrapping and case-sensitive search |
| Shortcuts | Search the desktop shortcut reference for your platform |

Connection options take effect the next time you connect. Lowering the scrollback limit can discard old output. Copy on selection replaces the system clipboard. Right-click paste still asks before sending multiline text. Use Shift + right-click for the menu.

[Desktop preview](https://jihanuo.github.io/EaseShell/?lang=en&scene=settings#workspace) · [Mobile preview](https://jihanuo.github.io/EaseShell/?lang=en&phone=settings#mobile) · [Interaction tests](../tests/settings.mjs) · [Storage tests](../src-tauri/src/storage/behavior.rs)
