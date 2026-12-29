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
    let observed = Arc::new(OnceLock::new());
    let verify = Verify {
        pin: None,
        observed: observed.clone(),
    };
    let _ = timeout(limit, client::connect(Arc::default(), (host, port), verify)).await?;
    observed
        .get()
        .cloned()
        .context("无法连接主机，请检查地址和端口。")
}
pub struct Session(client::Handle<Verify>);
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
        if let Authentication::Document(key, _) = &method {
            ensure!(
                !key.is_empty() && key.len() <= 1024 * 1024,
                "请检查私钥文件"
            );
        }
        let verify = Verify {
            pin: Some(pin),
            observed: Arc::default(),
        };
        let mut ssh = timeout(
            options.timeout,
            client::connect(Arc::new(options.client_config()), (host, port), verify),
        )
        .await?
        .context("无法确认主机身份，已停止连接。")?;
        let key = match method {
            Authentication::Agent(id) => {
                local_agent::login(&mut ssh, user, id).await?;
                return Ok(Self(ssh));
            }
            Authentication::Password(password) => {
                let auth = ssh.authenticate_password(user, password).await?;
                ensure!(auth.success(), "认证未通过");
                return Ok(Self(ssh));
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
        Ok(Self(ssh))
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
    requested: AtomicBool,
    event: Box<dyn Fn(&'static str) + Send + Sync>,
}
impl Pause {
    pub fn new(event: impl Fn(&'static str) + Send + Sync + 'static) -> Self {
        Self {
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
impl Transfer<'_> {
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
    ) -> Result<()> {
        let mut buf = vec![0; 65536];
        let mut n = 0;
        let mut prefix = self.pause.map(|_| Sha256::new());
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
        let tmp = child(dir, &format!(".ease-{}.part", uuid::Uuid::new_v4()))?;
        let mut flags = OpenFlags::WRITE | OpenFlags::CREATE | OpenFlags::EXCLUDE;
        if self.pause.is_some() {
            flags |= OpenFlags::READ;
        }
        let mut out = s.open_with_flags(&tmp, flags).await?;
        let result = async {
            let data = self.copy(input, &mut out, total).await;
            timeout(IO_LIMIT, out.shutdown())
                .await
                .context("文件读写超时")??;
            data?;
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
        let tmp = dst.with_file_name(format!(".ease-{}.part", uuid::Uuid::new_v4()));
        self.receive(s, src, &tmp, Some(dst)).await
    }
    /// Receive a fresh, private staging file owned by the caller. Only publish
    /// it to a document provider after this method returns success. The caller
    /// owns the enclosing temporary directory and removes it after the handoff.
    pub async fn stage_download(&self, s: &SftpSession, src: &str, cache: &Path) -> Result<()> {
        self.receive(s, src, cache, None).await
    }
    async fn receive(
        &self,
        s: &SftpSession,
        src: &str,
        tmp: &Path,
        publish: Option<&Path>,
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
            self.copy(&mut input, &mut output, total).await?;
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
        if publish.is_some() || result.is_err() {
            fs::remove_file(tmp)
                .await
                .context("请核对目标，本地临时文件可能残留")?;
        }
        result
    }
}
