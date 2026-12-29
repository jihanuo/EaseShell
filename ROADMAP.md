# Roadmap · 路线图

| Stage | Scope | Status |
| --- | --- | --- |
| M1 | SSH, SFTP, terminal and platform feasibility | Windows core tested. macOS, Linux and Android client acceptance pending. |
| M2–M4 | Hosts, tabs, terminal, visual file management | Windows preview |
| M4.1 | Bidirectional drag and drop | Windows routing and transfers tested separately. Continuous physical drag still needs manual checks. |
| M4.2–M4.4 | File operations, linked workspaces, remote editing | Windows preview |
| M4.5 | Bounded host concurrency and verified resume in one session | Windows preview |
| M5 | Daily use on Windows | Pending a week of use and real desktop checks |
| M5.1 | Split terminals, tab navigation, pins, config import, command palette, saved layout | Included in the developer preview |
| M5.2 | Optional shortcuts and lightweight monitoring | Evaluate after feedback. No background commands by default. |
| M6 | Platform previews | Publish separately after device validation |
| M7 | Stable releases | Pending upgrade, usability, reliability and distribution checks |

## Next validation

- Test Windows IME composition and clipboard use in an interactive editor and full-screen terminal applications.
- Verify drag gestures into the remote file list, onto subfolders and out to Explorer across DPI settings. Include cancellation, duplicate names and files with spaces.
- Test real daily workflows on Windows, record time to first transfer, failure recovery and reasons to switch tools.
- Test each additional desktop OS on a device. Android requires a separate touch and document-picker workflow.

## 中文进度

当前开放 Windows x64 开发预览。重点是 SSH 终端、可视化文件管理与低操作成本的传输。下一步是 Windows 日常试用、输入法和跨窗口拖放验收。macOS、Linux 桌面和 Android 在各自完成设备验证后才会提供下载。编译检查和回环测试不能代替实机验收。
