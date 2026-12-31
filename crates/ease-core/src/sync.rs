//! One-way, content-verified folder sync. All paths below an endpoint are relative.
use super::*;
use russh_sftp::client::RawSftpSession;
use russh_sftp::{client::error::Error, protocol::StatusCode};
use serde::Serialize;
use std::{collections::BTreeMap, path::PathBuf};

pub enum Root {
    Local(PathBuf),
    Remote(SftpSession, String),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mark {
    Directory,
    File(u64, [u8; 32]),
    Special,
}
pub type Tree = BTreeMap<String, Mark>;
pub type Cache = BTreeMap<String, (u64, u64, [u8; 32])>;
#[derive(Clone, Debug, Serialize)]
pub struct Change {
    pub path: String,
    pub action: String,
    pub size: String,
    #[serde(skip)]
    pub source: Option<Mark>,
    #[serde(skip)]
    pub target: Option<Mark>,
}
pub fn plan(mut a: Tree, b: Tree) -> Vec<Change> {
    let mut out = vec![];
    for (path, target) in b {
        let source = a.remove(&path);
        if source.as_ref() == Some(&target) && target != Mark::Special {
            continue;
        }
        let action = match (&source, &target) {
            (None, _) => "keep",
            (Some(Mark::File(..)), Mark::File(..)) => "replace",
            _ => "blocked",
        };
        out.push(change(path, source, Some(target), action));
    }
    for (p, m) in a {
        let action = match m {
            Mark::File(..) => "create",
            Mark::Directory => "mkdir",
            _ => "blocked",
        };
        out.push(change(p, Some(m), None, action))
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    let mut blocked = std::collections::HashSet::new();
    for c in &mut out {
        if c.path
            .match_indices('/')
            .any(|(i, _)| blocked.contains(&c.path[..i]))
        {
            c.action = "blocked".into();
        }
        if c.action == "blocked" {
            blocked.insert(c.path.clone());
        }
    }
    out
}
fn change(path: String, source: Option<Mark>, target: Option<Mark>, action: &str) -> Change {
    let size = match &source {
        Some(Mark::File(n, _)) => *n,
        _ => 0,
    };
    Change {
        path,
        source,
        target,
        action: action.into(),
        size: size.to_string(),
    }
}
trait Reader: AsyncRead + AsyncSeek + Unpin + Send {}
impl<T: AsyncRead + AsyncSeek + Unpin + Send> Reader for T {}
trait Writer: Reader + AsyncWrite {}
impl<T: Reader + AsyncWrite> Writer for T {}
fn safe(p: &str) -> Result<()> {
    for n in p.split('/') {
        child("/", n)?;
        ensure!(
            !n.contains(':') && !n.contains(char::is_control),
            "Invalid path"
        );
    }
    Ok(())
}
fn special(m: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    m.is_symlink()
}
impl Root {
    pub async fn remote(s: SftpSession, p: String) -> Result<Self> {
        s.set_timeout(IO_LIMIT.as_secs());
        ensure!(p.starts_with('/'), "Absolute path required");
        let p = s.canonicalize(p).await?;
        operations::checked(&s, &p, true).await?;
        Ok(Self::Remote(s, p))
    }
    pub fn path(&self) -> String {
        match self {
            Self::Local(p) => p.display().to_string(),
            Self::Remote(_, p) => p.clone(),
        }
    }
    fn remote_path(&self, p: &str) -> String {
        format!("{}/{}", self.path().trim_end_matches('/'), p)
    }
    async fn kind(&self, p: &str) -> Result<Option<Mark>> {
        Ok(self.inspect(p).await?.map(|(kind, _)| kind))
    }
    // Keep size, file type and timestamp from the same non-following lookup.
    // A cache hit then costs one LSTAT. A miss checks again after reading.
    async fn inspect(&self, p: &str) -> Result<Option<(Mark, Option<u64>)>> {
        if !p.is_empty() {
            safe(p)?
        }
        Ok(Some(match self {
            Self::Local(root) => {
                let m = match fs::symlink_metadata(root.join(p)).await {
                    Ok(m) => m,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                    Err(e) => return Err(e.into()),
                };
                if special(&m) {
                    (Mark::Special, None)
                } else if m.is_dir() {
                    (Mark::Directory, None)
                } else if m.is_file() {
                    let time = m
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .and_then(|d| d.as_nanos().try_into().ok());
                    (Mark::File(m.len(), [0; 32]), time)
                } else {
                    (Mark::Special, None)
                }
            }
            Self::Remote(s, root) => {
                let m = match s
                    .symlink_metadata(if p.is_empty() {
                        root.clone()
                    } else {
                        self.remote_path(p)
                    })
                    .await
                {
                    Ok(m) => m,
                    Err(Error::Status(e)) if e.status_code == StatusCode::NoSuchFile => {
                        return Ok(None)
                    }
                    Err(e) => return Err(e.into()),
                };
                if m.file_type().is_dir() {
                    (Mark::Directory, None)
                } else if m.file_type().is_file() {
                    (
                        Mark::File(m.size.context("Missing size")?, [0; 32]),
                        m.mtime.map(u64::from),
                    )
                } else {
                    (Mark::Special, None)
                }
            }
        }))
    }
    async fn parents(&self, p: &str) -> Result<()> {
        safe(p)?;
        ensure!(
            self.kind("").await? == Some(Mark::Directory),
            "Root changed"
        );
        for (i, _) in p.match_indices('/') {
            ensure!(
                self.kind(&p[..i]).await? == Some(Mark::Directory),
                "Parent missing or changed: {}",
                &p[..i]
            );
        }
        Ok(())
    }
    async fn reader(&self, p: &str) -> Result<Box<dyn Reader>> {
        Ok(match self {
            Self::Local(r) => Box::new(fs::File::open(r.join(p)).await?),
            Self::Remote(s, _) => Box::new(s.open(self.remote_path(p)).await?),
        })
    }
    async fn mark(&self, p: &str, stop: &AtomicBool) -> Result<Option<Mark>> {
        let m = self.kind(p).await?;
        let Some(Mark::File(size, _)) = m else {
            return Ok(m);
        };
        Ok(Some(Mark::File(size, self.digest(p, size, stop).await?)))
    }
    async fn digest(&self, p: &str, size: u64, stop: &AtomicBool) -> Result<[u8; 32]> {
        ensure!(!stop.load(Ordering::Relaxed), "Cancelled");
        let mut f = self.reader(p).await?;
        let mut hash = Sha256::new();
        let mut buf = vec![0; 65536];
        let mut count = 0;
        loop {
            ensure!(!stop.load(Ordering::Relaxed), "Cancelled");
            let n = timeout(IO_LIMIT, f.read(&mut buf)).await??;
            if n == 0 {
                break;
            }
            count += n as u64;
            hash.update(&buf[..n])
        }
        ensure!(size == count, "File changed during scan");
        Ok(hash.finalize().into())
    }
    pub async fn scan(
        &self,
        session: Option<&Session>,
        exclude: &[String],
        stop: &AtomicBool,
        progress: impl Fn(usize) + Send,
    ) -> Result<Tree> {
        self.scan_cached(session, exclude, stop, progress, &mut Cache::new())
            .await
    }
    pub async fn scan_cached(
        &self,
        session: Option<&Session>,
        exclude: &[String],
        stop: &AtomicBool,
        progress: impl Fn(usize) + Send,
        cache: &mut Cache,
    ) -> Result<Tree> {
        let raw = if let Some(session) = session {
            Some(
                timeout(IO_LIMIT, async {
                    let mut ch = session.0.channel_open_session().await?;
                    ch.request_subsystem(true, "sftp").await?;
                    wait_for_request(&mut ch, "SFTP").await?;
                    let raw = RawSftpSession::new(ch.into_stream());
                    raw.set_timeout(IO_LIMIT.as_secs());
                    raw.init().await?;
                    Ok::<_, anyhow::Error>(raw)
                })
                .await??,
            )
        } else {
            None
        };
        let mut stack = vec![String::new()];
        let mut tree = Tree::new();
        while let Some(dir) = stack.pop() {
            ensure!(!stop.load(Ordering::Relaxed), "Cancelled");
            if !dir.is_empty() {
                self.parents(&dir).await?;
            }
            ensure!(
                self.kind(&dir).await? == Some(Mark::Directory),
                "Directory changed"
            );
            let mut names = vec![];
            match self {
                Self::Local(root) => {
                    let mut rd = fs::read_dir(root.join(&dir)).await?;
                    while let Some(e) = rd.next_entry().await? {
                        ensure!(
                            names.len() < 100000 && !stop.load(Ordering::Relaxed),
                            "Scan cancelled or limit exceeded"
                        );
                        names.push(
                            e.file_name()
                                .into_string()
                                .map_err(|_| anyhow::anyhow!("Invalid filename"))?,
                        )
                    }
                }
                Self::Remote(_, root) => {
                    let base = if dir.is_empty() {
                        root.clone()
                    } else {
                        self.remote_path(&dir)
                    };
                    let reader = raw.as_ref().context("Missing scan session")?;
                    let handle = reader.opendir(base).await?.handle;
                    let result = async {
                        loop {
                            ensure!(!stop.load(Ordering::Relaxed), "Cancelled");
                            match reader.readdir(&handle).await {
                                Ok(batch) => {
                                    ensure!(!batch.files.is_empty(), "Empty SFTP response");
                                    for e in batch.files {
                                        if e.filename == "." || e.filename == ".." {
                                            continue;
                                        }
                                        ensure!(names.len() < 100000, "Directory limit exceeded");
                                        names.push(e.filename);
                                    }
                                }
                                Err(Error::Status(status))
                                    if status.status_code == StatusCode::Eof =>
                                {
                                    break
                                }
                                Err(e) => return Err(e.into()),
                            }
                        }
                        Ok::<_, anyhow::Error>(())
                    }
                    .await;
                    reader.close(handle).await?;
                    result?;
                }
            }
            for name in names {
                if name.starts_with(".ease-")
                    && (name.ends_with(".part")
                        || name.ends_with(".part.bak")
                        || name.ends_with(".part.probe"))
                {
                    bail!("Review unfinished transfer before syncing: {dir}/{name}");
                }
                if exclude.iter().any(|pat| {
                    pat.strip_prefix('*')
                        .map_or(pat == &name, |s| name.ends_with(s))
                }) {
                    continue;
                }
                child("/", &name)?;
                let p = if dir.is_empty() {
                    name
                } else {
                    format!("{dir}/{name}")
                };
                ensure!(!stop.load(Ordering::Relaxed), "Cancelled");
                let (kind, time) = self.inspect(&p).await?.context("Entry disappeared")?;
                let mark = match kind {
                    Mark::File(n, _) => {
                        if let Some((_, _, digest)) = cache
                            .get(&p)
                            .filter(|(len, t, _)| *len == n && Some(*t) == time)
                        {
                            Mark::File(n, *digest)
                        } else {
                            cache.remove(&p);
                            let digest = self.digest(&p, n, stop).await?;
                            ensure!(
                                self.inspect(&p).await? == Some((kind, time)),
                                "File changed during scan"
                            );
                            if let Some(t) = time {
                                cache.insert(p.clone(), (n, t, digest));
                            }
                            Mark::File(n, digest)
                        }
                    }
                    other => {
                        cache.remove(&p);
                        other
                    }
                };
                if mark == Mark::Directory {
                    stack.push(p.clone())
                }
                ensure!(tree.insert(p, mark).is_none(), "Duplicate entry");
                ensure!(tree.len() <= 100000, "Scan limit exceeded");
                progress(tree.len());
            }
        }
        Ok(tree)
    }
    async fn link(&self, a: &str, b: &str) -> Result<()> {
        match self {
            Self::Local(r) => fs::hard_link(r.join(a), r.join(b)).await?,
            Self::Remote(s, _) => ensure!(
                s.hardlink(&self.remote_path(a), &self.remote_path(b))
                    .await?,
                "No exclusive publish support"
            ),
        };
        Ok(())
    }
    async fn remove(&self, p: &str) -> Result<()> {
        match self {
            Self::Local(r) => fs::remove_file(r.join(p)).await?,
            Self::Remote(s, _) => s.remove_file(self.remote_path(p)).await?,
        };
        Ok(())
    }
    pub async fn apply(
        &self,
        src: &Root,
        c: &Change,
        tr: &Transfer<'_>,
        attempt: uuid::Uuid,
    ) -> Result<()> {
        let p = &c.path;
        src.parents(p).await?;
        self.parents(p).await?;
        ensure!(self.mark(p, tr.cancel).await? == c.target, "Target changed");
        ensure!(src.kind(p).await?.is_some(), "Source disappeared");
        if c.action == "mkdir" {
            ensure!(
                c.target.is_none() && src.kind(p).await? == Some(Mark::Directory),
                "Directory changed"
            );
            match self {
                Self::Local(r) => fs::create_dir(r.join(p)).await?,
                Self::Remote(s, _) => s.create_dir(self.remote_path(p)).await?,
            };
            return Ok(());
        }
        let Some(Mark::File(size, _)) = c.source else {
            bail!("Invalid selection")
        };
        ensure!(
            matches!(src.kind(p).await?,Some(Mark::File(n,_)) if n==size),
            "Source changed"
        );
        let parent = p
            .rsplit_once('/')
            .map_or(String::new(), |(d, _)| format!("{d}/"));
        let tmp = format!("{parent}.ease-{attempt}.part");
        let bak = format!("{tmp}.bak");
        let mut input = src.reader(p).await?;
        let mut out: Box<dyn Writer> = match self {
            Self::Local(r) => {
                let mut opts = fs::OpenOptions::new();
                opts.create_new(true).write(true);
                #[cfg(unix)]
                opts.mode(0o600);
                Box::new(opts.open(r.join(&tmp)).await?)
            }
            Self::Remote(s, _) => {
                Box::new(operations::exclusive(s, &self.remote_path(&tmp), Some(0o600)).await?)
            }
        };
        let stage = async {
            tr.copy(&mut input, &mut out, size, 0).await?;
            timeout(IO_LIMIT, out.flush()).await??;
            timeout(IO_LIMIT, out.shutdown()).await??;
            drop(out);
            drop(input);
            self.parents(p).await?;
            src.parents(p).await?;
            ensure!(
                self.mark(&tmp, tr.cancel).await? == c.source
                    && src.mark(p, tr.cancel).await? == c.source,
                "Source changed"
            );
            ensure!(self.mark(p, tr.cancel).await? == c.target, "Target changed");
            tr.check()?;
            Ok::<_, anyhow::Error>(())
        }
        .await;
        if let Err(e) = stage {
            self.remove(&tmp).await?;
            return Err(e);
        }
        let commit = async {
            if c.target.is_some() {
                ensure!(matches!(c.target, Some(Mark::File(..))), "Invalid target");
                match self {
                    Self::Local(r) => {
                        let m = fs::metadata(r.join(p)).await?;
                        ensure!(!m.permissions().readonly(), "Read-only");
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::PermissionsExt;
                            ensure!(m.permissions().mode() & 0o7000 == 0, "Special mode");
                        }
                        fs::set_permissions(r.join(&tmp), m.permissions()).await?;
                        self.link(p, &bak).await?;
                        ensure!(self.mark(p, tr.cancel).await? == c.target, "Target changed");
                        fs::rename(r.join(&tmp), r.join(p)).await?;
                    }
                    Self::Remote(s, _) => {
                        let m = operations::checked(s, &self.remote_path(p), false).await?;
                        let mode = m.permissions.context("Missing permissions")? & 0o7777;
                        ensure!(mode & 0o7000 == 0 && mode & 0o222 != 0, "Protected target");
                        s.set_metadata(
                            self.remote_path(&tmp),
                            russh_sftp::protocol::FileAttributes {
                                permissions: Some(mode),
                                ..Default::default()
                            },
                        )
                        .await?;
                        // Check exclusive publish support before moving the original.
                        let probe = format!("{tmp}.probe");
                        self.link(&tmp, &probe).await?;
                        self.remove(&probe).await?;
                        s.rename(self.remote_path(p), self.remote_path(&bak))
                            .await?;
                        let publish = async {
                            ensure!(
                                self.mark(&bak, tr.cancel).await? == c.target,
                                "Target changed"
                            );
                            self.link(&tmp, p).await
                        }
                        .await;
                        if let Err(e) = publish {
                            if self.kind(p).await?.is_none() {
                                self.link(&bak, p).await?;
                            }
                            return Err(e);
                        }
                        self.remove(&tmp).await?;
                    }
                }
            } else {
                self.link(&tmp, p).await?;
                self.remove(&tmp).await?;
            }
            ensure!(
                self.mark(p, &AtomicBool::new(false)).await? == c.source,
                "Check published file"
            );
            if c.target.is_some() {
                self.remove(&bak).await?
            }
            Ok::<_, anyhow::Error>(())
        }
        .await;
        commit.with_context(|| format!("Check target and staging files: {p}, {tmp}, {bak}"))
    }
}
