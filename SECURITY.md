# Security and support

The current public build is an unsigned Windows x64 developer preview. It has not undergone an independent audit. Use a non-production account with limited permissions for evaluation.

## Reporting a security issue

Use [private vulnerability reporting](https://github.com/jihanuo/EaseShell/security/advisories/new) to send the affected version, operating system and steps using fictional data. Keep sensitive reports out of public issues. Never attach live credentials, private keys, real host lists, complete logs or the workspace database.

## What is stored

- Local SQLite stores host addresses, usernames, optional key paths, public host identities, last-used timestamps, bookmarks, saved layouts, snippets and preferences. Snippets and saved paths are plain text. Do not put secrets into them. It is not an encrypted vault. Keep the profile directory private. A migration can leave a backup alongside the new database.
- Remembering a password or passphrase is optional and uses Windows Credential Manager. The portable flag only moves the workspace database. It does not move the credential store, private keys or WebView runtime data.
- SSH Agent uses a single selected local identity. EaseShell does not forward the agent. OpenSSH import parses static entries and skips unsupported routing rules. Desktop source builds after v0.2.1 can associate an existing local IdentityFile with a selected host. Check the host and key in the preview before importing a configuration. The SSH client reads the key when connecting.
- A first-use confirmation pins the host identity on successful authentication. The dialog does not display the fingerprint. For environments requiring out-of-band host key verification before the first login, use a client that supports that workflow. If a stored host key changes, stop and verify the change independently before resetting trust.
- Confirm the target directory when dragging files. Transfers interrupted during a final write can leave temporary files or an uncertain result. Inspect both sides before retrying. The editor checks the remote revision before replacing a file, without locking out other writers.

- **Clipboard and storage.** An explicit paste or drop grants access to the selected objects. Local cut items are copied. Copy on selection is off by default and can replace clipboard contents when enabled. Pasting an image creates a temporary PNG. A local download remains a real local file after it is copied.
- **Windows virtual files.** An application reading a file offer can start a remote download. Offer only files you intend to share. Replace the clipboard or disconnect to stop further access. The offer expires after 15 minutes. Check the destination if interrupted.
- **Android preview.** The app uses the system picker and one shared document at a time. Staged files can exist in the private cache during the transfer. Confirm the destination before sharing. A provider may keep an incomplete destination if the write is interrupted.
- **Temporary connections.** A one-time host is not saved as a profile. Commands, files and activity can still be recorded by the remote host and operating system. A saved workspace restores placeholders and requires explicit connection. Settings cannot turn off identity checks or the multiline paste prompt.

## 中文说明

当前为未签名的开发预览版，建议使用权限受限的测试账号。通过[私密报告](https://github.com/jihanuo/EaseShell/security/advisories/new)提交安全问题，请勿公开真实主机、口令、密钥、完整日志或数据库。

本地 SQLite 会保存主机资料、可选的私钥路径、公钥信任记录、最近连接时间、收藏、工作区、片段和偏好，数据库没有额外加密。选择记住的密码或私钥口令由 Windows 凭据管理器保存。首次连接采用首次信任，窗口不显示指纹。有首次连接前独立核验指纹要求的环境请采用支持该流程的客户端。已信任主机的身份变化会阻断连接，请先独立核实原因。

手动保存的片段和路径会以明文写入数据库。请勿把密钥或口令写进片段。临时连接不保存为主机，操作系统和远端仍可能记录活动。打开「选中即复制」会替换剪贴板内容。

Windows 复制到资源管理器时，读取剪贴板文件对象的应用可以请求下载内容。只复制允许分享的文件，使用后可复制其他内容替换剪贴板或断开连接。虚拟文件授权 15 分钟后过期。Android 通过系统选择器授权文件，传输中可能在应用缓存里保留临时副本。断线或取消后先检查目标，再决定是否重试。
