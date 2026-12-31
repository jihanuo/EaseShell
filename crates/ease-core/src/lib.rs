use anyhow::{bail, ensure, Context, Result};
use russh::{client, keys::*, *};
use russh_sftp::{client::SftpSession, protocol::OpenFlags};
use sha2::{Digest, Sha256};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, OnceLock,
    },
    time::Duration,
};
use tokio::{
    fs,
    io::{AsyncRead, AsyncReadExt, AsyncSeek, AsyncSeekExt, AsyncWrite, AsyncWriteExt},
    time::timeout,
};

const IO_LIMIT: Duration = Duration::from_secs(15);
struct Verify {
    pin: Option<String>,
    observed: Arc<OnceLock<Identity>>,
}
impl client::Handler for Verify {
    type Error = russh::Error;
    async fn check_server_key(
        &mut self,
        k: &PublicKeyOrCertificate,
    ) -> std::result::Result<bool, Self::Error> {
        let PublicKeyOrCertificate::PublicKey { key, .. } = k else {
            return Ok(false);
        };
        let fp = key.fingerprint(HashAlg::Sha256).to_string();
        let Ok(blob) = key.to_bytes() else {
            return Ok(false);
        };
        let _ = self.observed.set(Identity {
            fingerprint: fp.clone(),
            algorithm: key.algorithm().to_string(),
            blob,
        });
        Ok(self.pin.as_ref() == Some(&fp))
    }
}

pub async fn probe(host: &str, port: u16) -> Result<String> {
    Ok(identity(host, port).await?.fingerprint)
}
#[derive(Clone)]
pub struct Identity {
    pub fingerprint: String,
    pub algorithm: String,
    pub blob: Vec<u8>,
}
pub async fn identity(host: &str, port: u16) -> Result<Identity> {
    identity_with_timeout(host, port, Duration::from_secs(12)).await
}
pub async fn identity_with_timeout(host: &str, port: u16, limit: Duration) -> Result<Identity> {
    identity_via(host, port, limit, None).await
}
pub async fn identity_via(
    host: &str,
    port: u16,
    limit: Duration,
    jump: Option<&Session>,
) -> Result<Identity> {
    let observed = Arc::new(OnceLock::new());
    let verify = Verify {
        pin: None,
        observed: observed.clone(),
    };
    let _ = timeout(limit, handshake(host, port, Arc::default(), verify, jump)).await?;
    observed
        .get()
        .cloned()
        .context("无法连接主机，请检查地址和端口。")
}
pub struct Session(client::Handle<Verify>, String);
async fn handshake(
    host: &str,
    port: u16,
    config: Arc<client::Config>,
    verify: Verify,
    jump: Option<&Session>,
) -> Result<client::Handle<Verify>> {
    if let Some(session) = jump {
        let channel = session.direct(host, port).await?;
        Ok(client::connect_stream(config, channel.into_stream(), verify).await?)
    } else {
        Ok(client::connect(config, (host, port), verify).await?)
    }
}
impl Session {
    pub async fn direct(&self, host: &str, port: u16) -> Result<Pty> {
        Ok(self
            .0
            .channel_open_direct_tcpip(host, u32::from(port), "127.0.0.1", 0)
            .await?)
    }
}
pub type Pty = Channel<client::Msg>;
pub use russh::ChannelMsg as Frame;
async fn wait_for_request(ch: &mut Pty, name: &str) -> Result<()> {
    loop {
        match ch.wait().await {
            Some(Frame::Success) => return Ok(()),
            Some(Frame::WindowAdjusted { .. }) => continue,
            _ => {
                let _ = ch.close().await;
                bail!("服务器未确认 {name} 请求");
            }
        }
    }
}
mod local_agent;
pub use local_agent::identities as agent_identities;

/// One explicit authentication source for each connection. Do not log this value.
pub enum Authentication<'a> {
    Password(String),
    File(&'a Path, String),
    Document(&'a str, String),
    Agent(&'a str),
}

#[derive(Clone, Copy, Debug)]
pub struct ConnectionOptions {
    pub timeout: Duration,
    pub keepalive: Option<Duration>,
}

impl Default for ConnectionOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(15),
            keepalive: Some(Duration::from_secs(15)),
        }
    }
}
impl ConnectionOptions {
    fn client_config(self) -> client::Config {
        let mut config = client::Config::default();
        config.keepalive_interval = self.keepalive;
        config.keepalive_max = 3;
        config
    }
}

impl Session {
    pub async fn login(
        host: &str,
        port: u16,
        user: &str,
        pin: String,
        password: String,
        key: Option<&Path>,
    ) -> Result<Self> {
        let method = match key {
            Some(path) => Authentication::File(path, password),
            None => Authentication::Password(password),
        };
        Self::configured(host, port, user, pin, method, ConnectionOptions::default()).await
    }
    /// One-time document authorization. Never create a local key file.
    pub async fn login_document(
        host: &str,
        port: u16,
        user: &str,
        pin: String,
        password: String,
        key: &str,
    ) -> Result<Self> {
        Self::configured(
            host,
            port,
            user,
            pin,
            Authentication::Document(key, password),
            ConnectionOptions::default(),
        )
        .await
    }
    pub async fn login_agent(
        host: &str,
        port: u16,
        user: &str,
        pin: String,
        agent_id: &str,
    ) -> Result<Self> {
        Self::configured(
            host,
            port,
            user,
            pin,
            Authentication::Agent(agent_id),
            ConnectionOptions::default(),
        )
        .await
    }
    pub async fn configured(
        host: &str,
        port: u16,
        user: &str,
        pin: String,
        method: Authentication<'_>,
        options: ConnectionOptions,
    ) -> Result<Self> {
        Self::configured_via(host, port, user, pin, method, options, None).await
    }
    pub async fn configured_via(
        host: &str,
        port: u16,
        user: &str,
        pin: String,
        method: Authentication<'_>,
        options: ConnectionOptions,
        jump: Option<&Session>,
    ) -> Result<Self> {
        if let Authentication::Document(key, _) = &method {
            ensure!(
                !key.is_empty() && key.len() <= 1024 * 1024,
                "请检查私钥文件"
            );
        }
        let verify = Verify {
            pin: Some(pin.clone()),
            observed: Arc::default(),
        };
        let mut ssh = timeout(
            options.timeout,
            handshake(host, port, Arc::new(options.client_config()), verify, jump),
        )
        .await?
        .context("无法确认主机身份，已停止连接。")?;
        let key = match method {
            Authentication::Agent(id) => {
                local_agent::login(&mut ssh, user, id).await?;
                return Ok(Self(ssh, pin));
            }
            Authentication::Password(password) => {
                let auth = ssh.authenticate_password(user, password).await?;
                ensure!(auth.success(), "认证未通过");
                return Ok(Self(ssh, pin));
            }
            Authentication::File(path, phrase) => {
                load_secret_key(path, (!phrase.is_empty()).then_some(phrase.as_str()))
            }
            Authentication::Document(text, phrase) => {
                decode_secret_key(text, (!phrase.is_empty()).then_some(phrase.as_str()))
            }
        }
        .context("无法读取私钥，请检查文件和口令")?;
        let alg = ssh.best_supported_rsa_hash().await?.flatten();
        let auth = ssh
            .authenticate_publickey(user, PrivateKeyWithHashAlg::new(Arc::new(key), alg))
            .await?;
        ensure!(auth.success(), "认证未通过");
        Ok(Self(ssh, pin))
    }
    pub fn peer_key(&self) -> &str {
        &self.1
    }
    pub fn is_closed(&self) -> bool {
        self.0.is_closed()
    }
    pub async fn shell(&self, cols: u32, rows: u32) -> Result<Pty> {
        let mut ch = self.0.channel_open_session().await?;
        ch.request_pty(true, "xterm-256color", cols, rows, 0, 0, &[])
            .await?;
        wait_for_request(&mut ch, "PTY").await?;
        ch.request_shell(true).await?;
        wait_for_request(&mut ch, "Shell").await?;
        Ok(ch)
    }
    /// One bounded read-only exec channel, never the user's interactive PTY.
    pub async fn monitor(&self, group: &str) -> Result<String> {
        let cmd = match group {
            "sample" => {
                r#"LC_ALL=C; export LC_ALL
test -r /proc/stat && test -r /proc/meminfo || exit 32
printf '\n@cpu\n'; grep '^cpu' /proc/stat
printf '\n@mem\n'; cat /proc/meminfo
printf '\n@load\n'; cat /proc/loadavg
printf '\n@up\n'; cat /proc/uptime
printf '\n@net\n'; cat /proc/net/dev
printf '\n@gpu\n'
for f in /sys/class/drm/card[0-9]*/device/gpu_busy_percent; do
  if test -r "$f"; then cat "$f" 2>/dev/null; fi
done
if command -v nvidia-smi >/dev/null 2>&1 && command -v timeout >/dev/null 2>&1; then
  timeout -k 0.2 1 nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits 2>/dev/null
fi
printf '\n@end\n'"#
            }
            "disks" => "LC_ALL=C df -Pk",
            "processes" => "LC_ALL=C ps -eo pid=,pcpu=,rss=,comm= --sort=-pcpu | head -n 10",
            _ => bail!("unsupported"),
        };
        let mut ch = timeout(Duration::from_secs(2), self.0.channel_open_session())
            .await
            .context("timeout")??;
        let result = timeout(Duration::from_secs(3), async {
            ch.exec(true, cmd).await?;
            let mut out = Vec::new();
            let mut errors = 0;
            while let Some(msg) = ch.wait().await {
                match msg {
                    ChannelMsg::Data { data } => {
                        ensure!(out.len() + data.len() <= 65536, "limit");
                        out.extend_from_slice(&data);
                    }
                    ChannelMsg::ExtendedData { data, .. } => {
                        errors += data.len();
                        ensure!(errors <= 4096, "limit");
                    }
                    ChannelMsg::Failure | ChannelMsg::ExitStatus { exit_status: 32 } => {
                        bail!("unsupported")
                    }
                    ChannelMsg::Close => break,
                    _ => (),
                }
            }
            let text = String::from_utf8_lossy(&out);
            if group == "sample" {
                let Some((_, body)) = text.split_once("@cpu\n") else {
                    bail!("unsupported")
                };
                return Ok(format!(
                    "@cpu\n{}",
                    body.split("@end").next().unwrap_or_default()
                ));
            }
            Ok(text
                .lines()
                .filter(|l| {
                    let mut words = l.split_whitespace();
                    if group == "disks" {
                        words.nth(3).is_some_and(|n| n.parse::<u64>().is_ok())
                    } else {
                        words.next().is_some_and(|n| n.parse::<u32>().is_ok())
                    }
                })
                .take(128)
                .collect::<Vec<_>>()
                .join("\n"))
        })
        .await;
        let _ = timeout(Duration::from_millis(200), ch.close()).await;
        result.context("timeout")?
    }
    pub async fn sftp(&self) -> Result<SftpSession> {
        timeout(IO_LIMIT, self.open_sftp())
            .await
            .context("文件通道建立超时")?
    }
    async fn open_sftp(&self) -> Result<SftpSession> {
        let mut ch = self.0.channel_open_session().await?;
        ch.request_subsystem(true, "sftp").await?;
        wait_for_request(&mut ch, "SFTP").await?;
        Ok(SftpSession::new(ch.into_stream()).await?)
    }
    pub async fn disconnect(&self) -> Result<()> {
        self.0.disconnect(Disconnect::ByApplication, "", "").await?;
        Ok(())
    }
}

pub mod editor;
pub mod operations;
pub mod remote_reader;
pub mod search;
#[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub dir: bool,
    pub regular: bool,
    pub size: Option<u64>,
    pub modified: Option<u32>,
    pub mode: String,
}
pub async fn list(s: &SftpSession, path: &str) -> Result<Vec<Entry>> {
    let mut entries: Vec<_> = s
        .read_dir(path)
        .await?
        .map(|f| {
            let m = f.metadata();
            let kind = m.file_type();
            Entry {
                name: f.file_name(),
                dir: kind.is_dir(),
                regular: kind.is_file(),
                size: m.size,
                modified: m.mtime,
                mode: if m.permissions.is_some() {
                    format!(
                        "{}{}",
                        if kind.is_dir() {
                            "d"
                        } else if kind.is_symlink() {
                            "l"
                        } else if kind.is_file() {
                            "-"
                        } else {
                            "?"
                        },
                        m.permissions()
                    )
                } else {
                    "—".into()
                },
            }
        })
        .collect();
    entries.sort_by(|a, b| b.dir.cmp(&a.dir).then(a.name.cmp(&b.name)));
    Ok(entries)
}
pub fn child(dir: &str, name: &str) -> Result<String> {
    ensure!(
        dir.starts_with('/')
            && !name.is_empty()
            && name != "."
            && name != ".."
            && !name.contains(['/', '\\', '\0']),
        "无效的远程文件名"
    );
    Ok(format!("{}/{}", dir.trim_end_matches('/'), name))
}
pub struct Pause {
    scope: Option<String>,
    requested: AtomicBool,
    event: Box<dyn Fn(&'static str) + Send + Sync>,
}
impl Pause {
    pub fn resumable(mut self, scope: String) -> Self {
        self.scope = Some(scope);
        self
    }
    pub fn new(event: impl Fn(&'static str) + Send + Sync + 'static) -> Self {
        Self {
            scope: None,
            requested: AtomicBool::new(false),
            event: Box::new(event),
        }
    }
    pub fn request(&self, pause: bool) {
        self.requested.store(pause, Ordering::Release)
    }
    pub fn requested(&self) -> bool {
        self.requested.load(Ordering::Acquire)
    }
}
pub struct Transfer<'a> {
    pub pause: Option<&'a Pause>,
    pub cancel: &'a AtomicBool,
    pub progress: &'a (dyn Fn(u64, u64) + Sync),
}
type Parts = std::collections::HashMap<String, uuid::Uuid>;
static PART_DIR: OnceLock<std::path::PathBuf> = OnceLock::new();
pub fn set_resume_directory(dir: std::path::PathBuf) {
    let _ = PART_DIR.set(dir);
}
fn record_path(key: &str) -> Option<std::path::PathBuf> {
    Some(
        PART_DIR
            .get()?
            .join(format!("{:x}", Sha256::digest(key.as_bytes()))),
    )
}
static PARTS: std::sync::LazyLock<std::sync::Mutex<Parts>> =
    std::sync::LazyLock::new(Default::default);
fn take_part(key: &Option<String>) -> Option<uuid::Uuid> {
    if let Some(path) = record_path(key.as_ref()?) {
        let claimed = path.with_extension(uuid::Uuid::new_v4().to_string());
        if std::fs::rename(&path, &claimed).is_ok() {
            let id = std::fs::read_to_string(&claimed)
                .ok()
                .and_then(|text| text.parse().ok());
            let _ = std::fs::remove_file(claimed);
            return id;
        }
    }
    PARTS.lock().ok()?.remove(key.as_ref()?)
}
fn keep_part(key: Option<String>, id: uuid::Uuid) {
    if let Some(key) = key {
        if let Some(path) = record_path(&key) {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
                let staging = path.with_extension(id.to_string());
                if std::fs::write(&staging, id.to_string()).is_ok() {
                    if std::fs::rename(&staging, &path).is_ok() {
                        return;
                    }
                    let _ = std::fs::remove_file(staging);
                }
            }
        }
        if let Ok(mut parts) = PARTS.lock() {
            parts.insert(key, id);
        }
    }
}
impl Transfer<'_> {
    pub async fn matches_upload(
        &self,
        session: &Session,
        path: &Path,
        target: &str,
    ) -> Result<bool> {
        let s = session.sftp().await?;
        let attrs = operations::checked(&s, target, false).await?;
        let meta = fs::symlink_metadata(path).await?;
        if !meta.is_file() || attrs.size != Some(meta.len()) {
            return Ok(false);
        }
        let mut local = fs::File::open(path).await?;
        let mut remote = s.open(target).await?;
        let mut a = vec![0; 65536];
        let mut b = vec![0; 65536];
        let mut left = meta.len();
        while left > 0 {
            self.check()?;
            let size = left.min(a.len() as u64) as usize;
            local.read_exact(&mut a[..size]).await?;
            timeout(IO_LIMIT, remote.read_exact(&mut b[..size])).await??;
            if a[..size] != b[..size] {
                return Ok(false);
            }
            left -= size as u64;
        }
        let after = operations::checked(&s, target, false).await?;
        let now = fs::symlink_metadata(path).await?;
        Ok(after.size == attrs.size
            && after.mtime == attrs.mtime
            && now.len() == meta.len()
            && now.modified()? == meta.modified()?)
    }
    fn check(&self) -> Result<()> {
        ensure!(!self.cancel.load(Ordering::Relaxed), "传输已取消");
        Ok(())
    }
    // Re-read both prefixes from the original open handles, not a path
    // supplied by the UI. Never trust length alone on resume.
    async fn verify_prefix(
        &self,
        stream: &mut (impl AsyncRead + AsyncSeek + Unpin),
        n: u64,
        expected: &[u8],
        buf: &mut [u8],
    ) -> Result<()> {
        timeout(IO_LIMIT, stream.rewind()).await??;
        let mut remaining = n;
        let mut hash = Sha256::new();
        while remaining > 0 {
            self.check()?;
            let len = remaining.min(buf.len() as u64) as usize;
            timeout(IO_LIMIT, stream.read_exact(&mut buf[..len])).await??;
            hash.update(&buf[..len]);
            remaining -= len as u64;
        }
        ensure!(
            hash.finalize().as_slice() == expected,
            "已传输内容发生变化，请从头重试"
        );
        Ok(())
    }
    async fn copy(
        &self,
        mut r: impl AsyncRead + AsyncSeek + Unpin,
        mut w: impl AsyncWrite + AsyncRead + AsyncSeek + Unpin,
        total: u64,
        offset: u64,
    ) -> Result<()> {
        let mut buf = vec![0; 65536];
        let mut n = 0;
        let mut prefix = self.pause.map(|_| Sha256::new());
        ensure!(offset <= total, "临时文件过长");
        if offset > 0 {
            if let Some(gate) = self.pause {
                (gate.event)("checking");
            }
            let mut other = vec![0; buf.len()];
            while n < offset {
                self.check()?;
                let size = (offset - n).min(buf.len() as u64) as usize;
                timeout(IO_LIMIT, r.read_exact(&mut buf[..size])).await??;
                timeout(IO_LIMIT, w.read_exact(&mut other[..size])).await??;
                ensure!(
                    buf[..size] == other[..size],
                    "已传输内容发生变化，请从头重试"
                );
                if let Some(hash) = &mut prefix {
                    hash.update(&buf[..size]);
                }
                n += size as u64;
            }
            if let Some(gate) = self.pause {
                (gate.event)("running");
            }
            (self.progress)(n, total);
        }
        loop {
            self.check()?;
            if let Some(gate) = self.pause.filter(|p| p.requested()) {
                timeout(IO_LIMIT, w.flush()).await??;
                (gate.event)("paused");
                while gate.requested() {
                    self.check()?;
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                self.check()?;
                (gate.event)("checking");
                if let Some(digest) = &prefix {
                    let expected = digest.clone().finalize();
                    self.verify_prefix(&mut r, n, &expected, &mut buf).await?;
                    self.verify_prefix(&mut w, n, &expected, &mut buf).await?;
                }
                (gate.event)("running");
                continue;
            }
            let len = timeout(IO_LIMIT, r.read(&mut buf))
                .await
                .context("文件读写超时")??;
            if len == 0 {
                break;
            }
            n += len as u64;
            ensure!(n <= total, "源文件大小变化");
            timeout(IO_LIMIT, w.write_all(&buf[..len]))
                .await
                .context("文件读写超时")??;
            if let Some(digest) = &mut prefix {
                digest.update(&buf[..len]);
            }
            (self.progress)(n, total);
        }
        timeout(IO_LIMIT, w.flush())
            .await
            .context("文件读写超时")??;
        ensure!(n == total, "文件长度不一致");
        self.check()
    }
    pub async fn upload(&self, s: &SftpSession, src: &Path, dir: &str, name: &str) -> Result<()> {
        self.check()?;
        let meta = fs::symlink_metadata(src).await?;
        ensure!(meta.is_file(), "只支持普通文件");
        let input = fs::File::open(src).await?;
        self.upload_source(s, input, meta.len(), dir, name, Some((src, meta)))
            .await
    }
    /// Images stay in memory until confirmed and use the same non-overwriting commit.
    pub async fn upload_bytes(
        &self,
        s: &SftpSession,
        data: &[u8],
        dir: &str,
        name: &str,
    ) -> Result<()> {
        self.upload_source(
            s,
            std::io::Cursor::new(data),
            data.len() as u64,
            dir,
            name,
            None,
        )
        .await
    }
    async fn upload_source(
        &self,
        s: &SftpSession,
        input: impl AsyncRead + AsyncSeek + Unpin,
        total: u64,
        dir: &str,
        name: &str,
        verify: Option<(&Path, std::fs::Metadata)>,
    ) -> Result<()> {
        self.check()?;
        let dst = child(dir, name)?;
        ensure!(!s.try_exists(&dst).await?, "目标已存在，请另存");
        let scope = self.pause.and_then(|p| p.scope.as_ref());
        let key = scope.zip(verify.as_ref()).map(|(scope, (path, meta))| {
            format!(
                "up:{scope:?}:{path:?}:{dst:?}:{total}:{:?}",
                meta.modified().ok()
            )
        });
        let prior = take_part(&key);
        let id = prior.unwrap_or_else(uuid::Uuid::new_v4);
        let tmp = child(dir, &format!(".ease-{id}.part"))?;
        let mut flags = OpenFlags::WRITE | OpenFlags::CREATE | OpenFlags::EXCLUDE;
        if self.pause.is_some() {
            flags |= OpenFlags::READ;
        }
        let offset = if prior.is_some() {
            let meta = operations::checked(s, &tmp, false).await?;
            flags = OpenFlags::READ | OpenFlags::WRITE;
            meta.size.context("缺少文件大小")?
        } else {
            0
        };
        let mut out = s.open_with_flags(&tmp, flags).await?;
        let mut copying = true;
        let result = async {
            let data = self.copy(input, &mut out, total, offset).await;
            timeout(IO_LIMIT, out.shutdown())
                .await
                .context("文件读写超时")??;
            data?;
            copying = false;
            if let Some((src, meta)) = verify {
                let after = fs::symlink_metadata(src).await?;
                ensure!(
                    after.len() == meta.len() && after.modified()? == meta.modified()?,
                    "源已变化"
                );
            }
            ensure!(
                s.metadata(&tmp).await?.size == Some(total),
                "临时文件长度异常"
            );
            self.check()?;
            // A hard link publishes without overwriting a concurrent writer.
            if !s
                .hardlink(&tmp, &dst)
                .await
                .context("结果待核对，请检查远端目标")?
            {
                bail!("服务器不支持无覆盖硬链接提交")
            }
            ensure!(
                s.symlink_metadata(&dst).await.context("结果待核对")?.size == Some(total),
                "结果待核对"
            );
            Ok(())
        }
        .await;
        if copying && key.is_some() && self.check().is_ok() && s.metadata(&tmp).await.is_err() {
            keep_part(key, id);
            bail!("传输中断，重新选择相同文件和目录可核对续传")
        }
        if !matches!(
            timeout(Duration::from_secs(5), s.remove_file(&tmp)).await,
            Ok(Ok(()))
        ) {
            bail!("请核对目标，临时文件可能残留 {tmp}")
        }
        result
    }
    pub async fn download(&self, s: &SftpSession, src: &str, dst: &Path) -> Result<()> {
        self.check()?;
        ensure!(!dst.try_exists()?, "本地目标已存在，请另存");
        let key = if let Some(scope) = self.pause.and_then(|p| p.scope.as_ref()) {
            let meta = operations::checked(s, src, false).await?;
            Some(format!(
                "down:{scope:?}:{src:?}:{dst:?}:{:?}:{:?}",
                meta.size, meta.mtime
            ))
        } else {
            None
        };
        let prior = take_part(&key);
        let id = uuid::Uuid::new_v4();
        let tmp = dst.with_file_name(format!(".ease-{id}.part"));
        let previous = prior.map(|old| dst.with_file_name(format!(".ease-{old}.part")));
        let result = self
            .receive(s, src, &tmp, Some(dst), previous.as_deref())
            .await;
        if result.is_err()
            && self.check().is_ok()
            && key.is_some()
            && tmp.try_exists()?
            && s.metadata(src).await.is_err()
        {
            keep_part(key, id);
            bail!("传输中断，重新选择相同文件和目录可核对续传")
        }
        if result.is_err() && self.pause.is_some_and(|p| p.scope.is_some()) && tmp.try_exists()? {
            fs::remove_file(tmp).await?;
        }
        result
    }
    /// Receive a fresh, private staging file owned by the caller. Only publish
    /// it to a document provider after this method returns success. The caller
    /// owns the enclosing temporary directory and removes it after the handoff.
    pub async fn stage_download(&self, s: &SftpSession, src: &str, cache: &Path) -> Result<()> {
        self.receive(s, src, cache, None, None).await
    }
    async fn receive(
        &self,
        s: &SftpSession,
        src: &str,
        tmp: &Path,
        publish: Option<&Path>,
        previous: Option<&Path>,
    ) -> Result<()> {
        self.check()?;
        let meta = operations::checked(s, src, false).await?;
        let total = meta.size.context("缺少文件大小")?;
        let mut input = s.open(src).await?;
        let mut output = fs::OpenOptions::new()
            .read(self.pause.is_some())
            .write(true)
            .create_new(true)
            .open(tmp)
            .await?;
        let result = async {
            let mut offset = 0;
            if let Some(path) = previous {
                let meta = fs::symlink_metadata(path).await?;
                ensure!(meta.is_file() && meta.len() <= total, "临时文件已更改");
                let mut old = fs::File::open(path).await?;
                offset = tokio::io::copy(&mut old, &mut output).await?;
                drop(old);
                output.rewind().await?;
                fs::remove_file(path).await?;
            }
            self.copy(&mut input, &mut output, total, offset).await?;
            timeout(IO_LIMIT, input.shutdown())
                .await
                .context("文件读写超时")??;
            output.sync_all().await?;
            let last = operations::checked(s, src, false).await?;
            ensure!(
                last.size == meta.size && last.mtime == meta.mtime,
                "远程源已变化"
            );
            self.check()?;
            if let Some(dst) = publish {
                fs::hard_link(tmp, dst)
                    .await
                    .context("无法无覆盖提交，请检查重名与文件系统支持")?;
                ensure!(
                    fs::metadata(dst).await.context("结果待核对")?.len() == total,
                    "结果待核对"
                );
            } else {
                ensure!(output.metadata().await?.len() == total, "结果待核对");
            }
            Ok(())
        }
        .await;
        drop(output);
        if result.is_err() && publish.is_some() && self.pause.is_some_and(|p| p.scope.is_some()) {
            return result;
        }
        if publish.is_some() || result.is_err() {
            fs::remove_file(tmp)
                .await
                .context("请核对目标，本地临时文件可能残留")?;
        }
        result
    }
}
pub mod sync;
