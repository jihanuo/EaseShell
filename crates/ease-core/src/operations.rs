use super::{child, list, Entry, Transfer, IO_LIMIT};
use anyhow::{bail, ensure, Context, Result};
use russh_sftp::{
    client::{error::Error, SftpSession},
    protocol::{FileAttributes, OpenFlags, StatusCode},
};
use serde::Deserialize;
use tokio::{io::AsyncWriteExt, time::timeout};

#[derive(Deserialize, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Create,
    Rename,
    Copy,
    Move,
    Remove,
    Chmod,
}

#[derive(Deserialize)]
pub struct Change {
    pub action: Action,
    pub dir: String,
    pub items: Vec<Entry>,
    pub name: String,
    pub destination: String,
    pub mode: String,
}

async fn vacant(s: &SftpSession, path: &str) -> Result<()> {
    match s.symlink_metadata(path).await {
        Err(Error::Status(status)) if status.status_code == StatusCode::NoSuchFile => Ok(()),
        Ok(_) => bail!("目标已存在，请另存"),
        Err(e) => Err(e.into()),
    }
}
pub(super) async fn exclusive(
    s: &SftpSession,
    path: &str,
    permissions: Option<u32>,
) -> Result<russh_sftp::client::fs::File> {
    Ok(s.open_with_flags_and_attributes(
        path,
        OpenFlags::WRITE | OpenFlags::CREATE | OpenFlags::EXCLUDE,
        FileAttributes {
            permissions,
            ..Default::default()
        },
    )
    .await?)
}
pub(super) async fn checked(s: &SftpSession, path: &str, dir: bool) -> Result<FileAttributes> {
    let m = s.symlink_metadata(path).await?;
    ensure!(
        m.permissions.map(|p| p & 0o170000) == Some(if dir { 0o040000 } else { 0o100000 }),
        "不支持链接或特殊文件"
    );
    Ok(m)
}

// Stream through a bounded buffer. Publish each complete file without replacing an existing name.
async fn duplicate(
    s: &SftpSession,
    src: String,
    dst: String,
    dir: bool,
    transfer: &Transfer<'_>,
) -> Result<()> {
    let mut stack = vec![(src, dst, dir)];
    while let Some((from, to, folder)) = stack.pop() {
        transfer.check()?;
        let before = checked(s, &from, folder).await?;
        if folder {
            s.create_dir(&to).await?;
            for e in list(s, &from).await? {
                ensure!(e.dir || e.regular, "不支持链接或特殊文件");
                stack.push((child(&from, &e.name)?, child(&to, &e.name)?, e.dir));
            }
        } else {
            let total = before.size.context("缺少文件大小")?;
            let mut input = s.open(&from).await?;
            let tmp = child(
                &to[..=to.rfind('/').unwrap()],
                &format!(".ease-{}.part", uuid::Uuid::new_v4()),
            )?;
            let mut out = exclusive(s, &tmp, before.permissions.map(|p| p & 0o777)).await?;
            let result = async {
                // Close the server handle even when streaming is cancelled. Some
                // servers reject unlinking an open file.
                let copied = transfer.copy(&mut input, &mut out, total, 0).await;
                timeout(IO_LIMIT, out.shutdown()).await??;
                copied?;
                transfer.check()?;
                let after = checked(s, &from, false).await?;
                ensure!(
                    after.size == before.size
                        && after.mtime == before.mtime
                        && s.metadata(&tmp).await?.size == Some(total),
                    "源已变化"
                );
                vacant(s, &to).await?;
                s.rename(&tmp, &to).await?;
                Ok::<(), anyhow::Error>(())
            }
            .await;
            if result.is_err() && s.remove_file(&tmp).await.is_err() {
                bail!("请核对目标，临时文件可能残留 {tmp}");
            }
            result?;
        }
    }
    Ok(())
}

pub async fn apply(s: &SftpSession, c: &Change, transfer: &Transfer<'_>) -> Result<()> {
    use Action::*;
    let action = c.action;
    ensure!(
        c.dir.starts_with('/') && s.canonicalize(&c.dir).await? == c.dir,
        "目录已变化，请重新选择"
    );
    if action == Create {
        ensure!(c.items.is_empty(), "无效操作");
        let path = child(&c.dir, &c.name)?;
        vacant(s, &path).await?;
        exclusive(s, &path, None).await?.shutdown().await?;
        return Ok(());
    }
    ensure!(
        !c.items.is_empty() && c.items.len() <= 4096,
        "请选择 1 至 4096 项"
    );
    let single = c.items.len() == 1;
    ensure!(single || !matches!(action, Rename | Chmod), "无效操作");
    let target = if matches!(action, Move | Copy) {
        ensure!(c.destination.starts_with('/'), "请输入绝对路径");
        let p = s.canonicalize(&c.destination).await?;
        checked(s, &p, true).await?;
        p
    } else {
        c.dir.clone()
    };
    let snapshot = list(s, &c.dir).await?;
    let mut paths = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for item in &c.items {
        ensure!(
            seen.insert(&item.name) && snapshot.contains(item),
            "源已变化"
        );
        ensure!(item.dir || item.regular, "不支持链接或特殊文件");
        let src = child(&c.dir, &item.name)?;
        let dst = child(
            &target,
            if single && matches!(action, Copy | Move | Rename) {
                &c.name
            } else {
                &item.name
            },
        )?;
        if matches!(action, Copy | Move | Rename) {
            ensure!(
                !item.dir || (target != src && !target.starts_with(&format!("{src}/"))),
                "不能将文件夹放入自身"
            );
            vacant(s, &dst).await?;
        }
        if item.dir && action == Remove {
            checked(s, &src, true).await?;
            ensure!(list(s, &src).await?.is_empty(), "仅可删除空文件夹");
        }
        paths.push((src, dst, item));
    }
    for (src, dst, item) in paths {
        transfer.check()?;
        let meta = checked(s, &src, item.dir).await?;
        ensure!(
            meta.mtime == item.modified && (item.dir || meta.size == item.size),
            "源已变化"
        );
        match action {
            Create => unreachable!(),
            Rename | Move => {
                vacant(s, &dst).await?;
                s.rename(src, dst).await?;
            }
            Copy => duplicate(s, src, dst, item.dir, transfer).await?,
            Remove if item.dir => s.remove_dir(src).await?,
            Remove => s.remove_file(src).await?,
            Chmod => {
                ensure!(
                    c.mode.len() == 3 && c.mode.bytes().all(|b| matches!(b, b'0'..=b'7')),
                    "请输入三位八进制权限"
                );
                let mode = u32::from_str_radix(&c.mode, 8)? | (meta.permissions.unwrap() & 0o7000);
                s.set_metadata(
                    &src,
                    FileAttributes {
                        permissions: Some(mode),
                        ..Default::default()
                    },
                )
                .await?;
                ensure!(
                    checked(s, &src, item.dir).await?.permissions.unwrap() & 0o7777 == mode,
                    "服务器未应用所选权限"
                );
            }
        }
    }
    Ok(())
}
