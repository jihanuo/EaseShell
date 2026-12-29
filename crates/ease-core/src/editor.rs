use super::{
    child,
    operations::{checked, exclusive},
    IO_LIMIT,
};
use anyhow::{bail, ensure, Result};
use russh_sftp::{
    client::SftpSession,
    protocol::{FileAttributes, OpenFlags},
};
use sha2::{Digest, Sha256};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    time::timeout,
};

const LIMIT: usize = 1024 * 1024;
const LARGE: &str = "仅支持编辑 1 MiB 以内的文本文件";
const CONFLICT: &str = "远端文件已更改，未覆盖";
const INVALID: &str = "无法无损解码此文件";
const BINARY: &str = "此文件不是可编辑的文本";
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Document {
    pub text: String,
    pub encoding: String,
    pub eol: String,
    pub revision: String,
}

fn encode(d: &Document) -> Result<Vec<u8>> {
    ensure!(d.text.len() <= LIMIT * 4, LARGE);
    ensure!(!d.text.contains(['\0', '\r']), BINARY);
    let text = match d.eol.as_str() {
        "LF" => d.text.clone(),
        "CRLF" => d.text.replace('\n', "\r\n"),
        "CR" => d.text.replace('\n', "\r"),
        _ => bail!("请先选择统一的换行符"),
    };
    let data = match d.encoding.as_str() {
        "UTF-8" => text.into_bytes(),
        "UTF-8 BOM" => [b"\xef\xbb\xbf".as_slice(), text.as_bytes()].concat(),
        "UTF-16LE" | "UTF-16BE" => std::iter::once(0xfeff)
            .chain(text.encode_utf16())
            .flat_map(|u| {
                if d.encoding == "UTF-16LE" {
                    u.to_le_bytes()
                } else {
                    u.to_be_bytes()
                }
            })
            .collect(),
        "GBK" => {
            let (bytes, _, loss) = encoding_rs::GBK.encode(&text);
            ensure!(
                !loss
                    && encoding_rs::GBK
                        .decode_without_bom_handling_and_without_replacement(&bytes)
                        .as_deref()
                        == Some(text.as_str()),
                "GBK 无法表示部分字符，请改用 UTF-8"
            );
            bytes.into_owned()
        }
        _ => bail!(INVALID),
    };
    ensure!(data.len() <= LIMIT, LARGE);
    Ok(data)
}

fn decode(data: &[u8], hint: &str, revision: String) -> Result<Document> {
    let (encoding, text) = if let Some(raw) = data.strip_prefix(b"\xef\xbb\xbf") {
        (
            "UTF-8 BOM",
            String::from_utf8(raw.to_vec())
                .map_err(|_| INVALID)
                .map_err(anyhow::Error::msg)?,
        )
    } else if data.starts_with(b"\xff\xfe") || data.starts_with(b"\xfe\xff") {
        let little = data[0] == 255;
        let codec = if little {
            encoding_rs::UTF_16LE
        } else {
            encoding_rs::UTF_16BE
        };
        (
            if little { "UTF-16LE" } else { "UTF-16BE" },
            codec
                .decode_without_bom_handling_and_without_replacement(&data[2..])
                .ok_or_else(|| anyhow::anyhow!(INVALID))?
                .into_owned(),
        )
    } else if hint == "GBK" || (hint == "auto" && std::str::from_utf8(data).is_err()) {
        let t = encoding_rs::GBK
            .decode_without_bom_handling_and_without_replacement(data)
            .ok_or_else(|| anyhow::anyhow!(INVALID))?;
        ensure!(encoding_rs::GBK.encode(&t).0 == data, INVALID);
        ("GBK", t.into_owned())
    } else {
        (
            "UTF-8",
            std::str::from_utf8(data)
                .map_err(|_| anyhow::anyhow!(INVALID))?
                .to_owned(),
        )
    };
    ensure!(
        !text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t' | '\x0c')),
        BINARY
    );
    let rest = text.replace("\r\n", "");
    let styles = [
        (rest.len() != text.len(), "CRLF"),
        (rest.contains('\r'), "CR"),
        (rest.contains('\n'), "LF"),
    ];
    let mut found = styles.iter().filter(|s| s.0);
    let mut eol = found.next().map_or("LF", |s| s.1);
    if found.next().is_some() {
        eol = "Mixed"
    }
    Ok(Document {
        text: text.replace("\r\n", "\n").replace('\r', "\n"),
        encoding: encoding.into(),
        eol: eol.into(),
        revision,
    })
}

fn attrs(m: &FileAttributes) -> String {
    format!("{:?}", (m.size, m.mtime, m.permissions, m.uid, m.gid))
}
async fn snapshot(s: &SftpSession, p: &str) -> Result<(Vec<u8>, String, FileAttributes)> {
    ensure!(
        p.starts_with('/') && !p.contains(char::is_control) && !p.split('/').any(|v| v == ".."),
        "文件路径无效"
    );
    let m = checked(s, p, false).await?;
    ensure!(m.size.is_some_and(|n| n <= LIMIT as u64), LARGE);
    let mut f = s.open(p).await?;
    ensure!(attrs(&m) == attrs(&f.metadata().await?), CONFLICT);
    let mut data = Vec::new();
    timeout(
        IO_LIMIT,
        (&mut f).take(LIMIT as u64 + 1).read_to_end(&mut data),
    )
    .await??;
    f.shutdown().await?;
    ensure!(
        Some(data.len() as u64) == m.size && attrs(&m) == attrs(&checked(s, p, false).await?),
        CONFLICT
    );
    let revision = format!("{}-{:x}", attrs(&m), Sha256::digest(&data));
    Ok((data, revision, m))
}
pub async fn open(s: &SftpSession, path: &str, hint: &str) -> Result<Document> {
    s.set_timeout(IO_LIMIT.as_secs());
    let (bytes, revision, _) = snapshot(s, path).await?;
    decode(&bytes, hint, revision)
}

async fn cleanup(s: &SftpSession, path: &str) -> Result<()> {
    ensure!(
        matches!(
            timeout(std::time::Duration::from_secs(5), s.remove_file(path)).await,
            Ok(Ok(()))
        ),
        "请核对目标，临时文件可能残留 {path}"
    );
    Ok(())
}

// SFTP v3 rename refuses existing destinations. Never truncate the source.
// Check again after moving it aside, so even a late intervening edit is preserved.
pub async fn save(s: &SftpSession, path: &str, d: &Document) -> Result<String> {
    s.set_timeout(IO_LIMIT.as_secs());
    let bytes = encode(d)?;
    let (_, rev, m) = snapshot(s, path).await?;
    ensure!(rev == d.revision, CONFLICT);
    let mode = m.permissions.unwrap_or_default() & 0o7777;
    ensure!(mode & 0o7000 == 0 && mode & 0o222 != 0, "请检查文件权限");
    s.open_with_flags(path, OpenFlags::WRITE)
        .await?
        .shutdown()
        .await?;
    let dir = path.rsplit_once('/').unwrap().0;
    let stem = format!(".ease-{}", uuid::Uuid::new_v4());
    let tmp = child(
        if dir.is_empty() { "/" } else { dir },
        &format!("{stem}.part"),
    )?;
    let bak = format!("{tmp}.bak");
    let mut f = exclusive(s, &tmp, Some(0o600)).await?;
    let stage = async {
        for chunk in bytes.chunks(32768) {
            timeout(IO_LIMIT, f.write_all(chunk)).await??;
        }
        // Queued writes wait for acknowledgements in flush, outside the
        // SFTP request timer. Bound the drain even if the channel disappears.
        timeout(IO_LIMIT, f.flush()).await??;
        timeout(IO_LIMIT, f.shutdown()).await??;
        let staged = checked(s, &tmp, false).await?;
        ensure!(
            staged.uid == m.uid && staged.gid == m.gid,
            "无法保留文件所属用户或组"
        );
        if staged.permissions.unwrap_or_default() & 0o7777 != mode {
            s.set_metadata(
                &tmp,
                FileAttributes {
                    permissions: Some(mode),
                    ..Default::default()
                },
            )
            .await?;
        }
        let (actual, revision, meta) = snapshot(s, &tmp).await?;
        ensure!(
            actual == bytes && meta.permissions == m.permissions,
            "临时文件校验失败"
        );
        ensure!(snapshot(s, path).await?.1 == rev, CONFLICT);
        Ok::<_, anyhow::Error>(revision)
    }
    .await;
    let new_rev = match stage {
        Ok(r) => r,
        Err(e) => {
            drop(f);
            cleanup(s, &tmp).await?;
            return Err(e);
        }
    };
    if s.rename(path, &bak).await.is_err() {
        let _ = cleanup(s, &tmp).await;
        bail!("检查原文件和备份 {}", bak)
    }
    let publish = async {
        ensure!(snapshot(s, &bak).await?.1 == rev, CONFLICT);
        s.rename(&tmp, path).await?;
        Ok::<_, anyhow::Error>(())
    }
    .await;
    if let Err(e) = publish {
        let restored = s.rename(&bak, path).await;
        let cleaned = cleanup(s, &tmp).await;
        ensure!(restored.is_ok(), "检查原文件和备份 {}", bak);
        cleaned?;
        return Err(e);
    }
    ensure!(
        s.remove_file(&bak).await.is_ok(),
        "已写入，请检查备份 {}",
        bak
    );
    Ok(new_rev)
}
