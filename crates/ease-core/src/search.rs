//! Bounded, cancellable filename search over one SFTP channel. Never send a
//! command to the shell and never follow symbolic links.
use super::{child, list, Entry, SftpSession};
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    sync::atomic::{AtomicBool, Ordering},
};

#[derive(Deserialize)]
pub struct Query {
    pub root: String,
    pub pattern: String,
    pub min: Option<u64>,
    pub max: Option<u64>,
}
#[derive(Serialize, Debug)]
pub struct Found {
    pub dir: String,
    pub entry: Entry,
}
#[derive(Serialize, Debug, Default)]
pub struct Summary {
    pub visited: usize,
    pub matches: usize,
    pub skipped: usize,
    pub unreadable: usize,
    pub limited: bool,
    pub cancelled: bool,
}
fn matches(name: &str, pattern: &str) -> bool {
    let name = name.to_lowercase();
    if !pattern.contains(['*', '?']) {
        return name.contains(pattern);
    }
    let p = pattern.chars().collect::<Vec<_>>();
    let n = name.chars().collect::<Vec<_>>();
    let (mut i, mut j, mut star, mut retry) = (0, 0, None, 0);
    while i < n.len() {
        if p.get(j) == Some(&'*') {
            star = Some(j);
            retry = i;
            j += 1
        } else if p.get(j) == Some(&'?') || p.get(j) == Some(&n[i]) {
            i += 1;
            j += 1
        } else if let Some(prev) = star {
            retry += 1;
            i = retry;
            j = prev + 1
        } else {
            return false;
        }
    }
    p[j..].iter().all(|c| *c == '*')
}
pub async fn find(
    s: &SftpSession,
    q: &Query,
    stop: &AtomicBool,
    mut page: impl FnMut(Vec<Found>) -> bool,
) -> Result<Summary> {
    ensure!(
        q.root.starts_with('/')
            && !q.root.contains(char::is_control)
            && q.root.len() <= 8192
            && q.pattern.len() <= 256
            && q.min.unwrap_or(0) <= q.max.unwrap_or(u64::MAX),
        "请检查目录、名称或大小范围"
    );
    let pattern = q.pattern.trim().to_lowercase();
    let mut queue = VecDeque::from([(q.root.clone(), 0u8)]);
    let mut summary = Summary::default();
    let mut batch = Vec::new();
    let mut inspected = 0;
    let cancelled = || stop.load(Ordering::Relaxed);
    'walk: while let Some((dir, depth)) = queue.pop_front() {
        if cancelled() {
            break;
        }
        if summary.visited >= 4096 {
            summary.limited = true;
            break;
        }
        summary.visited += 1;
        match s.symlink_metadata(&dir).await {
            Ok(m) if m.file_type().is_dir() => (),
            Ok(_) => {
                summary.skipped += 1;
                continue;
            }
            Err(_) => {
                summary.unreadable += 1;
                continue;
            }
        }
        if cancelled() {
            break;
        }
        let Ok(entries) = list(s, &dir).await else {
            summary.unreadable += 1;
            continue;
        };
        for entry in entries {
            if cancelled() {
                break 'walk;
            }
            inspected += 1;
            if inspected > 50000 {
                summary.limited = true;
                break 'walk;
            }
            let Ok(path) = child(&dir, &entry.name) else {
                summary.skipped += 1;
                continue;
            };
            if entry.name.contains(char::is_control)
                || path.len() > 8192
                || (!entry.dir && !entry.regular)
            {
                summary.skipped += 1;
                continue;
            }
            if entry.dir {
                if depth < 8 && queue.len() + summary.visited < 4096 {
                    queue.push_back((path, depth + 1))
                } else {
                    summary.limited = true;
                }
            }
            if (q.min.is_some() || q.max.is_some())
                && (entry.dir
                    || !entry.size.is_some_and(|size| {
                        size >= q.min.unwrap_or(0) && size <= q.max.unwrap_or(u64::MAX)
                    }))
            {
                continue;
            }
            if !matches(&entry.name, &pattern) {
                continue;
            }
            summary.matches += 1;
            batch.push(Found {
                dir: dir.clone(),
                entry,
            });
            if batch.len() == 50 && !page(std::mem::take(&mut batch)) {
                summary.cancelled = true;
                break 'walk;
            }
            if summary.matches >= 1000 {
                summary.limited = true;
                break 'walk;
            }
        }
        if !cancelled() && !batch.is_empty() && !page(std::mem::take(&mut batch)) {
            summary.cancelled = true;
            break;
        }
        tokio::task::yield_now().await;
    }
    summary.cancelled |= cancelled();
    Ok(summary)
}
#[test]
fn glob_and_literal() {
    assert!(matches("日志-1.TXT", "日志-?.txt"));
    assert!(matches("some-file", "file"));
    assert!(matches("file.bin", "*.*"));
    assert!(!matches("file.bin", "*.txt"));
    assert!(!matches("one", "??"));
}
