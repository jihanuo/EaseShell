# Security and support

The current public build is an unsigned Windows x64 developer preview. It has not undergone an independent audit. Use a non-production account with limited permissions for evaluation.

## Reporting a security issue

Use [private vulnerability reporting](https://github.com/jihanuo/EaseShell/security/advisories/new) to send the affected version, operating system and steps using fictional data. Keep sensitive reports out of public issues. Never attach live credentials, private keys, real host lists, complete logs or the workspace database.

## What is stored

- Local SQLite stores host addresses, usernames, optional key paths, public host identities and UI preferences. It is not an encrypted vault. Keep the profile directory private. A migration can leave a backup alongside the new database.
- Remembering a password or passphrase is optional and uses Windows Credential Manager. The portable flag only moves the workspace database. It does not move the credential store, private keys or WebView runtime data.
- SSH Agent uses a single selected local identity. EaseShell does not forward the agent. OpenSSH import parses static entries. It skips unsupported routing rules and does not evaluate expressions or load keys from the imported file.
- A first-use confirmation pins the host identity on successful authentication. The dialog does not display the fingerprint. For environments requiring out-of-band host key verification before the first login, use a client that supports that workflow. If a stored host key changes, stop and verify the change independently before resetting trust.
- Confirm the target directory when dragging files. Transfers interrupted during a final write can leave temporary files or an uncertain result. Inspect both sides before retrying. The editor checks the remote revision before replacing a file, without locking out other writers.

## 中文说明

当前为未签名的开发预览版，建议使用权限受限的测试账号。通过[私密报告](https://github.com/jihanuo/EaseShell/security/advisories/new)提交安全问题，请勿公开真实主机、口令、密钥、完整日志或数据库。

本地 SQLite 会保存主机资料、可选的私钥路径、公钥信任记录和界面偏好，数据库没有额外加密。选择记住的密码或私钥口令由 Windows 凭据管理器保存。首次连接采用首次信任，窗口不显示指纹。有首次连接前独立核验指纹要求的环境请采用支持该流程的客户端。已信任主机的身份变化会阻断连接，请先独立核实原因。
