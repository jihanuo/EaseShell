//! A seekable SFTP source for OS file promises. Bytes are fetched only after
//! the recipient requests a stream. Keep at most one open file per stream.
use super::{child, operations, Entry, Session, SftpSession, IO_LIMIT};
use anyhow::{ensure, Result};
use russh_sftp::client::fs::File;
use tokio::{
    io::{AsyncReadExt, AsyncSeekExt},
    time::timeout,
};

pub struct Reader {
    channel: SftpSession,
    file: File,
    pos: u64,
    size: u64,
    modified: Option<u32>,
}
impl Reader {
    pub async fn open(ssh: &Session, dir: &str, item: &Entry) -> Result<Self> {
        ensure!(
            item.regular && !item.dir && item.size.is_some(),
            "仅支持普通文件"
        );
        let path = child(dir, &item.name)?;
        let channel = ssh.sftp().await?;
        ensure!(channel.canonicalize(dir).await? == dir, "目录已变化");
        let meta = operations::checked(&channel, &path, false).await?;
        ensure!(
            meta.mtime == item.modified && meta.size == item.size,
            "源已变化"
        );
        let file = channel.open(&path).await?;
        let reader = Self {
            channel,
            file,
            pos: 0,
            size: item.size.unwrap_or_default(),
            modified: item.modified,
        };
        reader.verify().await?;
        Ok(reader)
    }
    async fn verify(&self) -> Result<()> {
        let meta = timeout(IO_LIMIT, self.file.metadata()).await??;
        ensure!(
            meta.file_type().is_file()
                && meta.size == Some(self.size)
                && meta.mtime == self.modified,
            "源已变化"
        );
        Ok(())
    }
    pub async fn read_at(&mut self, pos: u64, out: &mut [u8]) -> Result<usize> {
        if pos >= self.size {
            self.verify().await?;
            return Ok(0);
        }
        let n = (self.size - pos).min(out.len() as u64) as usize;
        if pos != self.pos {
            timeout(IO_LIMIT, self.file.seek(std::io::SeekFrom::Start(pos))).await??;
        }
        timeout(IO_LIMIT, self.file.read_exact(&mut out[..n])).await??;
        self.pos = pos + n as u64;
        if self.pos == self.size {
            self.verify().await?
        }
        Ok(n)
    }
    pub async fn close(self) {
        let _ = timeout(IO_LIMIT, self.file.close()).await;
        let _ = self.channel.close().await;
    }
}
