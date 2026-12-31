# Roadmap · 路线图

| Stage | Scope | Status |
| --- | --- | --- |
| M1 | SSH, SFTP, terminal and platform feasibility | Windows core tested. macOS, Linux and Android client acceptance pending. |
| M2–M4 | Hosts, tabs, terminal, visual file management | Windows preview |
| M4.1 | Bidirectional drag and drop | Verified two-way drags and cancellation with Explorer on a Windows test desktop. Mixed-DPI checks remain open. |
| M4.2–M4.4 | File operations, linked workspaces, remote editing | Windows preview |
| M4.5 | Bounded host concurrency and verified resume in one session | Windows preview |
| M5 | Daily use on Windows | Pending a week of use and real desktop checks |
| M5.1 | Split terminals, tab navigation, pins, config import, command palette, saved layout | Included in the developer preview |
| M5.2 | Snippets, command navigation and one-time reminders | Included in v0.2 where supported. No background shell commands. |
| [v0.2](docs/V0.2_PRODUCT_AND_DEVELOPMENT.md) | Desktop clipboard, file handoff, search, saved workspaces and [settings](docs/SETTINGS.md#english) | Windows x64 developer preview. See [validation](docs/VALIDATION.md) |
| [Cross-platform preview](https://github.com/jihanuo/EaseShell/releases/tag/v0.3.0-platform.1) | Ubuntu 24.04 x64, macOS Intel and Apple Silicon, Android ARM64 | Test builds available. Manual device acceptance pending |
| Android | One-handed session switcher, extra keys and system documents | Debug builds only. ARM64 hardware acceptance pending |
| M6 | Platform previews | Publish separately after device validation |
| M7 | Stable releases | Pending upgrade, usability, reliability and distribution checks |

## Next validation

- Test Windows IME composition and clipboard use in an interactive editor and full-screen terminal applications.
- Verify drag gestures into the remote file list, onto subfolders and out to Explorer across DPI settings. Include cancellation, duplicate names and files with spaces.
- Test real daily workflows on Windows, record time to first transfer, failure recovery and reasons to switch tools.
- Test each additional desktop OS on a device. On Android, test the soft keyboard, document-provider permissions, background interruption and recovery on ARM64 hardware.

## 中文进度

可[按系统下载](https://jihanuo.github.io/EaseShell/#start) Windows x64 预览版，以及 Ubuntu 24.04 x64、macOS 双架构和 Android ARM64 调试测试包。[验收记录](docs/VALIDATION.md)区分自动化结果和实机待办。下一步包括 Windows 日常试用、输入法和多屏拖放验证，以及其他平台的设备验收。
