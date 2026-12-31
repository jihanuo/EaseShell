# EaseShell 体验评审 · 2027 年 1 月

我们从下载客户端开始，依次检查连接主机、查找文件和同步目录。测试中发现，打开大目录时界面会卡顿，切走后服务端还在读文件。同步时，筛选条件也会隐藏已经勾选的文件，用户可能多传或覆盖文件。本轮优先解决这些问题。

| 原则 | 本轮改动 | 还需关注 |
| --- | --- | --- |
| 轻量 | 编辑、导入和同步按需加载，大目录只绘制可见区域附近的文件行，关闭清单时释放数据 | 多个会话长期运行时的内存和后台开销 |
| 快速 | 直接粘贴 SSH 地址，减少重复的远端文件查询，切换目录时中止旧读取 | 网络慢时，首次显示仍需等当前目录读完 |
| 方便 | 官网按系统提供下载，桌面可以逐级选远端目录，执行同步前核对筛选外的勾选项 | 跨设备文件操作、断线恢复和手机多文件下载 |

[下载页](https://jihanuo.github.io/EaseShell/#start)已上线。客户端改动在 [feature/folder-sync](https://github.com/jihanuo/EaseShell/tree/feature/folder-sync)，本轮从 `f7cfbe9` 更新到 [`c2e2d6e`](https://github.com/jihanuo/EaseShell/tree/c2e2d6eb6c005e50987f37252287f645c4ad857d)。官网仍提供公开预览版 [Windows v0.3.0](https://github.com/jihanuo/EaseShell/releases/tag/v0.3.0) 和[其他平台 v0.3.0-platform.1](https://github.com/jihanuo/EaseShell/releases/tag/v0.3.0-platform.1)。下文的客户端改动尚未发布到这些下载入口。

## 从下载到第一次连接

[Tabby](https://tabby.sh/) 和 [Termius](https://www.termius.com/) 将下载作为首页的主要操作。EaseShell 还需要讲清楚同一系统下不同包的用途。Windows 提供安装版和 ZIP，Mac 明列 Apple 芯片和 Intel，Linux 标出 Ubuntu 24.04 x64，Android 标出 ARM64 测试包。保留手动切换，方便在一台电脑上替另一台设备下载。可以直接分享 [Mac 下载页](https://jihanuo.github.io/EaseShell/?os=macos#start)。

[Electerm 快速连接](https://github.com/electerm/electerm/wiki/quick-connect)支持临时连接，[Termius 的 Windows 客户端](https://www.termius.com/free-ssh-client-for-windows)允许在搜索框输入 SSH 地址。EaseShell 把这两种操作放进现有的主机搜索框。

- 按 `Ctrl+K`，用分组、名称、用户名和地址组合查找。上下键选主机，默认回车打开终端，`Shift+Enter` 打开文件。若偏好设置中选了优先打开文件，两者互换。Mac 用 `⌘+K` 搜索。
- 粘贴 `ssh -p 2222 dev@build.example` 可匹配已有连接。没有匹配项时，回车打开填好字段的临时连接。新增主机的地址栏也能解析常见的 `-l`、`-p` 和 IPv6 写法。
- 手机沿用主机搜索与临时连接入口，文件页保留触控操作和底部操作栏。参考 [Termius 移动端 SFTP 设计](https://www.termius.com/blog/rethinking-sftp-for-mobile)，桌面同步清单尚未放到手机上。

## 找到文件，切换目录

对照 [WinSCP 文件快捷键](https://winscp.net/eng/docs/ui_commander_key)、[GNOME 文件浏览](https://help.gnome.org/gnome-help/files-browse.html)与 [Finder 快捷键](https://support.apple.com/en-us/102650)，常用操作应能直接在文件列表完成。

| 目的 | Windows / Linux | macOS |
| --- | --- | --- |
| 定位路径、筛选当前目录 | Ctrl+L、Ctrl+F | ⌘+L、⌘+F |
| 打开、返回上级 | Enter、Backspace | ⌘+↓、⌘+↑ |
| 后退、前进 | Alt+← / → | ⌥+← / → |
| 多选、翻页 | Shift+↑ / ↓、PgUp / PgDn | 同左 |
| 重命名 | F2 | Return |

列表聚焦时可以直接键入文件名前缀。跨屏选择、刷新后恢复选中项、从终端定位文件，都按文件名找到对应行。切换筛选条件时清空旧选择，避免把不再可见的文件一起下载。

[WinSCP 同步浏览](https://winscp.net/eng/docs/task_navigate)允许左右两侧从不同目录出发。EaseShell 之前会重复递增请求编号，导致有效结果被当作过期响应丢弃。现在以联动开启时的两个根目录为准。左侧从 `/build` 进入 `/build/css`，右侧从 `/publish` 跟进 `/publish/css`。等待期间用户已操作右栏，旧响应就不再改变右栏。联动浏览只切换位置。

切换目录、关闭文件页或退出选目录窗口时，客户端会停止该视图上一次的 SFTP 读取。左右两栏分别管理各自的请求。输入路径回车后，旧目录再返回也不会打断新路径的查找。上传前核对目标是否重名、正在执行的传输和终端会话各自独立。

## 确认这次要同步哪些文件

参考 [WinSCP 同步清单](https://winscp.net/eng/docs/ui_synchronize_checklist)，把决定权放在写入之前。支持本机与远端、两台已连接的远端主机之间的手动单向更新。要换方向，先交换两端再比较。

1. 点路径旁的文件夹图标，可从主目录、上一级或常用位置逐级查找。子目录支持筛选。知道绝对路径也可以直接粘贴。
2. 比较后按状态或相对路径筛选。确认匹配范围后，点「只选匹配项」。它会替换原来的选择，匹配的冲突项也会被选上，仍需确认覆盖。
3. 筛选外仍有勾选时，主按钮先变为「查看全部已选」。例如只看 `app.conf` 时，之前勾选的 `logo.svg` 不会被直接写入。
4. 目标端单独改过的文件默认不选。覆盖前要确认，改变勾选后重新确认。目标独有的文件保留。关闭未执行的计划时释放后台比较结果和临时目录授权。

详见[同步使用与验收记录](FOLDER_SYNC_ACCEPTANCE.md)。快速比较会复用相同大小和修改时间的缓存，可能漏掉时间与大小都没变的修改。需要核对内容时选完整比较。

## 实包测试发现的问题

**已经切走，旧目录还在读。** 旧版会丢弃迟到的结果，但服务端仍会列完旧目录。新版给每次列表读取分配独立标识。切换时只关闭对应的 SFTP 通道，保留 SSH 连接。实现见[界面请求管理](../src/browse.ts)和[通道管理](../src-tauri/src/browse.rs)。

用两个隔离的本机 SSH 服务测试。在含 1,001 个文件的目录中，让服务端暂停首次返回。此时先回到根目录，再进入另一个文件夹，确认其内容已显示，最后放行旧请求。旧版 `838597b` 继续枚举了 1,003 项，包含 `.` 和 `..`。新版在首批 128 项后结束读取。随后在原连接上继续传输并核对内容。这项测试已加入 [Windows 实包回归](../tests/preview-sync.mjs)。

另做了三轮延迟测试。服务端每 128 项暂停 120 ms，发送首批前切回根目录，再进入另一个文件夹。新目录显示后，旧版每次还会发起 6 批读取，分别延续 802、759、775 ms。新版三次均为 0 批。已发出的请求仍可能返回，客户端会忽略这些结果。

这项优化减少了离开目录后的额外读取。留在该目录等它完整打开，前后各测一次，从双击到显示首行分别为 1.38 秒和 1.40 秒。延迟只加在目录返回上，未模拟 SSH 握手、网络抖动或丢包。下一步要缩短的是首次显示前的等待。

**大量文件能浏览，比较却中断。** 首次比较 1,001 个小文件时，服务端返回 `Invalid file handle`。缩小到 135 个文件和 135 个空目录即可复现。测试服务器使用四字节编号，旧版 SFTP 库把无法表示为 UTF-8 的句柄转成文本，下一次请求拿到的字节已不同。采用[上游的二进制句柄修复](https://github.com/AspectUnk/russh-sftp/commit/bb2dff4e70dc0fbceb809c641deed8e67a04c120)，将已有的 `russh-sftp` 从 2.4.0 升至 4.0.0。测试核对两轮完整目录树和文件内容，并覆盖读取期间同大小文件的修改时间发生变化。

文件大小、类型、修改时间现在从一次查询中取得。首次读取后再查一次，后续快速比较命中缓存只需查一次。用相同的 135 个文件，服务端记录两轮比较的文件属性请求从 810 次降到 405 次，两轮合计打开文件均为 135 次。这里统计文件的 `LSTAT` 请求，未计入目录查询、读写和 SSH 握手。

**精简 Linux 桌面点击选文件没有反应。** 旧 DEB 只声明了 WebKitGTK 和 GTK 运行库。文件上传、私钥选取和本机同步目录还要用到[系统文件选择服务](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html)。采用 [Tauri 的 Linux 配置](https://v2.tauri.app/reference/config/#platform-specific-configuration)，让 APT 安装服务，并在 GTK、KDE 或 GNOME 后端中选一个。已在[隔离的 Ubuntu 24.04 桌面](https://github.com/jihanuo/EaseShell/actions/runs/53027333072)实际通过系统对话框选中含空格的文件、核对内容及取消选目录，另验证 DEB 声明和 APT 模拟安装。旧版用户在精简 Xfce 上遇到同样问题，可以安装 `xdg-desktop-portal` 和 `xdg-desktop-portal-gtk` 后重新登录桌面。

**反复比较后，已关闭的窗口仍占内存。** 用鼠标点击「比较差异」后，原按钮随进度切换被移除。Windows WebView2 仍持有旧窗口的元素，键盘触发时未复现。现在比较、取消和同步按钮在任务期间只切换可见性。关闭面板时照常释放比较结果。

用 1,001 个文件连续执行 24 次打开目录、比较、筛选、关闭。静置 10 秒后主动触发垃圾回收，观察测试页面。

| WebView2 页面 | 修复前 `47d3aeb` | 修复后 `838597b` | 加入目录取消 `c2e2d6e` |
| --- | ---: | ---: | ---: |
| DOM 节点数 | 27,035 | 1,187 | 1,188 |
| 事件监听数量 | 3,490 | 335 | 335 |
| JavaScript 堆使用量 | 15.62 MiB | 10.63 MiB | 10.64 MiB |

两个修复版本从第 1 轮到第 24 轮的节点数和监听数量都保持一致。通过弱引用检查，24 个关闭的窗口全部回收。页面堆仍有波动，这组数据不能代表整个程序的常驻内存。

在 `c2e2d6e` 的测试中，快速比较首次耗时 3.43 秒，需要读取文件内容。其余 23 次使用相同文件，比较中位数为 0.86 秒。计时从点击按钮到能筛选结果，两个 SSH 服务都运行在本机，未模拟公网延迟。

## 性能实测

### 目录响应

桌面端和手机端对超过 80 项的目录采用[可见区域渲染](https://vuejs.org/guide/best-practices/performance.html#virtualize-large-lists)，只创建视口附近的行。文件排序复用同一个自然排序比较器，选中项按名称查找。

| 3,000 个文件 | 原版列表 `cdbab6f` | 本次预览 `c2e2d6e` |
| --- | ---: | ---: |
| 数据返回至首行显示 | 511 ms | 25 ms |
| 全选至界面更新 | 252 ms | 34 ms |
| 首屏实际创建的文件行 | 3,000 | 27 |

两版使用同一测试脚本和模拟数据，浏览器为 Edge 159.0.4402.78，视口为 1280 × 720。模拟数据按 Rust 后端的字典序排列，前端再自然排序。预热一轮后取七轮中位数，首行出现或触发全选后再等两个动画帧。全选校验完整数量。**以上均不含网络、远端读目录和跨进程传输时间。**

单独复测 `c2e2d6e` 的首行显示和全选分别为 24 ms 和 34 ms。改用反序输入对照两版，首行显示由 561 ms 降到 20 ms，全选由 195 ms 降到 34 ms。桌面和手机界面另测了 10,002 项列表的末尾定位、选择和筛选。

### 加载与资源

| 项目 | 优化前 | 本次预览 |
| --- | ---: | ---: |
| 官网中文首屏资源 | 544,999 B | 311,619 B |
| 官网英文首屏资源 | 1,030,455 B | 314,714 B |
| 客户端入口 JavaScript，gzip | 164.29 kB | 158.16 kB |
| 客户端入口 CSS，gzip | 11.72 kB | 10.09 kB |
| Windows 主程序 | 11,791,360 B | 11,828,224 B |

网站对照 `14206f2` 和 `3ec0680`。Edge 新会话，1440 × 900，启用减少动态效果，首屏网络空闲前不滚动。累计页面和资源的 `decodedBodySize`，按解码后大小计算，中文减少约 43%，英文约 69%。首屏外媒体延后加载，英文页避免重复请求中文截图。该数据不能推算实际下载流量。

客户端按需加载编辑器、主机导入、同步面板等功能。同步复用现有 SSH 连接，无需在远端安装服务或另带同步程序。相较于 `f7cfbe9`，Windows 主程序增加 36 KiB，最终预览 ZIP 为 5,446,601 字节。

### Windows 启动与空闲占用

| 版本 | 两轮启动中位数 | 空闲私有工作集均值 |
| --- | ---: | ---: |
| 旧版 `f7cfbe9` | 778 ms、574 ms | 90.12 MiB、94.34 MiB |
| 中间预览 `e55552e` | 515 ms、533 ms | 93.12 MiB、92.56 MiB |
| 修复旧清单回收 `838597b` | 640 ms、801 ms | 94.14 MiB、92.08 MiB |
| 本次预览 `c2e2d6e` | 538 ms、776 ms | 90.89 MiB、90.11 MiB |

同一台 Windows x64 电脑，28 个逻辑处理器。每组用新便携目录连续启动 5 次，计时到「添加主机」可用。另启动一次，空闲 60 秒后每 10 秒采样，共 180 秒。统计主进程和 WebView2 子进程的私有工作集。

为减少测试顺序的影响，每个版本各用独立的便携目录，分别预热一次，再交替启动，每组交换先后顺序。记录从创建进程到「添加主机」可操作的时间。

| 与旧版 `f7cfbe9` 对照 | 配对次数 | 旧版中位数 | 新版中位数 | 新版更快的组数 |
| --- | ---: | ---: | ---: | ---: |
| `838597b` | 10 | 545 ms | 557 ms | 4 |
| `c2e2d6e` | 10 | 506.5 ms | 534.5 ms | 1 |
| `c2e2d6e` 复测 | 20 | 783 ms | 714.5 ms | 11 |

前两轮每 25 ms 查询一次控件状态。`c2e2d6e` 的 10 组配对差值中位数为慢 27 ms，接近一次查询间隔。复测改为每 10 ms 查询一次，交换第一组的启动顺序，配对差值中位数为快 25 ms。两次结果方向不同，旧版本身也有明显波动。可以确认大目录响应和关闭比较窗口后的对象回收有改善。客户端整体启动时间和空闲内存还没有稳定的改善。

## 验证与复测

- [官网部署](https://github.com/jihanuo/EaseShell/actions/runs/53012970459)后核对六个下载文件及中英文截图。本地覆盖两种语言各 13 种布局、系统选择、键盘、缩放和深链接。
- Windows 实包使用独立便携目录和两个本地 SSH 服务。进入包含 1,001 个文件的目录，测试末行、筛选、键盘和上级导航。两端同步后逐个读取 1,001 个目标文件，另核对两个目标独有文件未变。还覆盖筛选外勾选、目标另改、覆盖重确认和取消。测试只使用临时数据。
- 本地前端 26 个单测和 16 组界面脚本通过。Rust 运行格式检查、Clippy、单元测试与 SSH/SFTP 回环场景，覆盖编辑、断点续传、同步、断线及写满。
- [桌面与 Android ARM64 构建](https://github.com/jihanuo/EaseShell/actions/runs/53035220133)使用同一提交 `c2e2d6e`。Windows 实测从系统剪贴板粘贴文件到 WebView2，上传后核对内容。Ubuntu 在 X11 上用 GNOME Files 和 KDE Dolphin 核对文件剪贴板操作，见[桌面互操作验证](https://github.com/jihanuo/EaseShell/actions/runs/53035293136)。
- [Android x86_64 模拟器](https://github.com/jihanuo/EaseShell/actions/runs/53035281474)验证 WebView、系统文件选择和取消操作。ARM64 完成构建，尚未在 ARM64 真机上核对触控和后台恢复。

在配置好项目工具链、Edge 和 `tests/requirements.txt` 的 Windows 上，从仓库根目录运行。对照旧版时使用同一份基准脚本和测试夹具。

~~~powershell
npm run check
npm run build
npm run test:files
node tests/directory-benchmark.mjs 3000 7 sftp
node tests/directory-benchmark.mjs 3000 7 reverse
python tests/loopback.py cargo test --locked -p ease-core --test sync -- --include-ignored
python scripts/package.py --preview ux-c2e2d6e
$archive = 'artifacts/preview/build-ux-c2e2d6e/EaseShell-v0.3.0-ux-c2e2d6e-windows-x64.zip'
$env:EASE_SYNC_CYCLES = '24'
python tests/loopback.py pwsh.exe -NoProfile -File tests/preview-sync.ps1 -Archive $archive
pwsh.exe -NoProfile -File scripts/measure-windows.ps1 -Archive $archive
~~~

## 下一轮优先级

| 顺序 | 尚存的问题 | 验收办法 |
| --- | --- | --- |
| 1 | 弱网下仍要读完整个当前目录才会显示首行 | 分别测量 SFTP 建立、[目录读取](../crates/ease-core/src/lib.rs)、排序、传给界面、首行显示的耗时。比较分批返回和当前方案，验证一万项时的排序稳定性、滚动位置与全选范围。切换目录时继续验证旧读取停止 |
| 2 | 多会话和反复比较的内存仍需跟踪。同步单端上限 10 万项，扫描树与差异仍保存在内存中 | 分别测空闲、五个会话、反复打开关闭大目录及同步清单。记录峰值、关闭后占用和后台请求数，验证比较结果确实回收 |
| 3 | 跨端使用仍有实机缺口 | 干净 Linux 桌面验证文件选择服务依赖，在 Wayland 与 Finder 测真实拖放，在 Android ARM64 真机测触控、跨应用选取文件与后台恢复。移动端多文件下载先明确保存位置和同名策略 |

正式发行前还要覆盖真实两机弱网中断、权限与空间不足时的恢复，以及 Mac 分发与首次打开体验。自动双向合并、镜像删除、常驻同步和移动端文件夹同步均未开放。
