# 文件夹同步 · 桌面预览验收记录

对应 [技术方案](FOLDER_SYNC_TECHNICAL_PLAN.md)。应用代码 f7cfbe9，2bafcbc 仅增加故障测试与调整 Windows 测试环境。此功能未发布为正式版本。

## 使用流程

1. 在同一个 EaseShell 工作区连接参与同步的主机。右键远程文件夹或文件页空白处，选择「同步文件夹…」。也可从传输面板进入。两台远程主机需要各自已连接。
2. 本机端使用系统目录选择器，远端选择已连接的主机并填写绝对路径。右上角箭头交换来源与目标。保存任务后可重新加载路径与过滤规则，本机目录需要重新授权。
3. 选择完整比较或快速比较。首次均读取内容。完整比较每次计算摘要；快速比较在大小与修改时间均不变时复用本地缓存，可能漏掉同时间同大小的改动。排除规则可填逗号分隔的名称与后缀，例如 .git, node_modules, *.log。
4. 新增、更新、目标已变与仅目标存在的项目分开列出。已有文件覆盖需确认，目标独有项不删除。传输按文件顺序执行，暂停发生在文件边界。点击关闭可收起正在执行的面板，右下角可重新展开。
5. 遇错停止。重新比较可跳过已完成项；有未决记录时先用完整比较。若报告 .ease-*.part 或 .bak，先核对目标、源和备份，不能直接删除这些文件。完整扫描会阻止把残留临时文件复制到另一端。

## 验证范围

- [跨平台主验证](https://github.com/jihanuo/EaseShell/actions/runs/52923590573) 与 [桌面补充验证](https://github.com/jihanuo/EaseShell/actions/runs/52925986209)。测试中的 A、B 为独立端口、不同主机身份、不同根目录的 AsyncSSH 服务。无公司服务器或业务目录参与。
- [Windows 资源管理器](https://github.com/jihanuo/EaseShell/actions/runs/52925982066) 和 [Linux 文件管理器](https://github.com/jihanuo/EaseShell/actions/runs/52923594988) 验证原有桌面互操作。早期 Windows CI 控制台遮挡拖放点，改为寻找真实桌面后重跑通过。
- [Android 模拟器](https://github.com/jihanuo/EaseShell/actions/runs/52923599415) 与 ARM64 构建验证原有移动功能。未在 Android 开放同步，无 iOS 交付项。
- Windows 本地运行 npm run check、npm run build、npm run test:files、Clippy 和双端回环。浏览器用模拟 IPC 覆盖入口、方向、勾选与覆盖确认。故障夹具覆盖目标写满、取消及断线，断言原件仍可读取且字节未变。
- Ubuntu 24.04.5 Xfce 虚拟机使用 CI 的 Linux DEB 解包运行，在独立配置目录通过真实图形界面和本机 OpenSSH 测试账号完成上传、同大小更新、重复比较、目标单独改变，前两次核对 SHA-256，最后一次确认默认未勾选。
- Windows release 主程序 11,791,360 字节，本机旧版 11,535,872 字节。两份可执行文件以相同 Deflate 9 压缩后增加 102,866 字节。实际预览 ZIP 含依赖和声明，5,680,481 字节。未增加 Cargo 依赖或外置同步引擎。
- Linux 开发构建本地扫描 100,000 个空文件单目录约 22.4 秒，测试进程峰值 35,584 KiB。10 GiB 稀疏文件本地全量读取及摘要约 133.5 秒。以上不代表跨网吞吐或整个 UI 进程的内存占用。

## 复测命令

在已安装 tests/requirements.txt 的环境中执行。故障测试独立启动夹具，避免断线与写满开关影响其他测试。

~~~sh
python tests/loopback.py cargo test --locked -p ease-core --test sync -- --include-ignored
python tests/loopback.py cargo test --locked -p ease-core --test sync_faults -- --ignored
npm run check
npm run build
npm run test:files
~~~

## 尚未达到完整发行门槛的部分

- 本轮为 S0/S1 手动单向更新，反转需重新比较。双向自动合并、镜像删除、定时、后台常驻和跨任务字节级续传不在本轮。
- 同步配置保存在客户端本地存储，SQLite 保存基线、摘要缓存及未决记录。扫描使用原始 SFTP 分批读目录，仍在内存中维护树并将差异一次返回前端，每页渲染 100 项。单端上限 100,000 项。未实现全量磁盘索引、后端分页和其他窗口的进度订阅。
- 进程间同数据目录使用一个全局写锁。普通操作和外部程序不共享该锁。替换前再次检查内容，SFTP 改名与发布之间仍有短暂间隙，需服务器支持硬链接。未承诺 ACL、所有者或时间戳完整复制。无自动回滚整个目录或自动清理未知备份。
- 单个任务遇错后通过重扫恢复，未提供自动重连续跑、逐项另存两份、远端弹窗树形选目录。尚未验证所有崩溃时点、真实两机弱网和大文件全链路吞吐、macOS 实机交互与 Linux Wayland。
