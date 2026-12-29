//! The OS clipboard is inspected only for an explicit paste or an open menu.
//! Local paths stay in Rust. A remote selection is a short-lived private format.
use crate::{
    err,
    files::{self, Choice},
    Active, App, Entry, R,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Arc, Weak},
    time::{Duration, Instant},
};
use tauri::State;

#[cfg(windows)]
mod ole;
mod picture;
#[cfg(windows)]
#[tauri::command]
pub async fn export_remote(
    state: State<'_, App>,
    id: String,
    dir: String,
    items: Vec<Entry>,
    drag: bool,
) -> R<()> {
    let active = state.get(&id)?;
    ole::export(&active, dir, items, drag).await
}
#[cfg(windows)]
#[path = "win.rs"]
mod platform;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod platform;
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
#[path = "unsupported.rs"]
mod platform;

const CHANGED: &str = "剪贴板内容已变化，请重新粘贴";
const INVALID: &str = "请先将文件保存到本机，或选择文件上传";
const IMAGE_LIMIT: usize = 16 * 1024 * 1024;
#[cfg(desktop)]
const REMOTE_FORMAT: &str = "dev.easeshell.remote-files";
#[cfg(desktop)]
const MAX_TEXT: usize = 1024 * 1024;
#[derive(Default)]
struct Native {
    paths: Vec<PathBuf>,
    reference: Option<String>,
    png: Option<Vec<u8>>,
    #[cfg(windows)]
    dib: Option<Vec<u8>>,
    #[cfg(target_os = "linux")]
    portal: Option<String>,
    text: Option<String>,
    cut: bool,
}
#[derive(Serialize, Default, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Formats {
    files: bool,
    remote: bool,
    image: bool,
    text: bool,
    stamp: u64,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    paste_local_files: bool,
    drop_local_files: bool,
    copy_downloaded_files: bool,
    copy_remote_within_session: bool,
    drag_remote_to_os: bool,
    paste_remote_into_os: bool,
    platform: &'static str,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Paste {
    files: Vec<Choice>,
    cut: bool,
    text: Option<String>,
    image: Option<String>,
    remote: Option<Selection>,
    stamp: u64,
    rejected: Vec<String>,
}
#[derive(serde::Serialize, Clone)]
pub struct Selection {
    dir: String,
    items: Vec<Entry>,
}
pub struct LocalReference {
    token: String,
    session: Weak<Active>,
    created: Instant,
    selection: Selection,
}
#[cfg_attr(mobile, allow(dead_code))]
enum Export {
    Files(Vec<PathBuf>),
    Remote(String),
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
fn file_url(uri: &str) -> R<PathBuf> {
    let rest = uri
        .strip_prefix("file:///")
        .or_else(|| uri.strip_prefix("file://localhost/"))
        .ok_or(INVALID)?;
    // Check the original spelling first. Some URL parsers normalize four slashes.
    if rest.starts_with('/')
        || rest.contains(['?', '#', '\\'])
        || rest.contains("%00")
        || rest.to_ascii_lowercase().contains("%2f")
        || rest.to_ascii_lowercase().contains("%5c")
    {
        return Err(INVALID.into());
    }
    let url = url::Url::parse(uri).map_err(|_| INVALID)?;
    if url.query().is_some()
        || url.fragment().is_some()
        || url.host().is_some()
        || url.path().starts_with("//")
        || uri.contains(['\0', '\n', '\r'])
    {
        return Err(INVALID.into());
    }
    let path = url.to_file_path().map_err(|_| INVALID)?;
    if !path.is_absolute() || path.file_name().is_none() || path.to_string_lossy().contains('\0') {
        return Err(INVALID.into());
    }
    Ok(path)
}

async fn on_ui<T: Send + 'static>(
    window: &tauri::Window,
    f: impl FnOnce(isize) -> R<T> + Send + 'static,
) -> R<T> {
    #[cfg(windows)]
    let hwnd = window.hwnd().map_err(err)?.0 as isize;
    #[cfg(not(windows))]
    let hwnd = 0;
    let (tx, rx) = tokio::sync::oneshot::channel();
    window
        .run_on_main_thread(move || {
            let _ = tx.send(f(hwnd));
        })
        .map_err(err)?;
    rx.await.map_err(err)?
}

#[tauri::command]
pub async fn exchange_capabilities(window: tauri::Window) -> Capabilities {
    let available = on_ui(&window, |_| Ok(platform::available()))
        .await
        .unwrap_or(false);
    Capabilities {
        paste_local_files: available,
        drop_local_files: cfg!(desktop),
        copy_downloaded_files: available,
        copy_remote_within_session: available,
        drag_remote_to_os: cfg!(windows),
        paste_remote_into_os: cfg!(windows) && available,
        platform: std::env::consts::OS,
    }
}
#[tauri::command]
pub async fn paste_formats(window: tauri::Window) -> R<Formats> {
    on_ui(&window, |_| platform::formats()).await
}

#[tauri::command]
pub async fn inspect_paste(window: tauri::Window, state: State<'_, App>, id: String) -> R<Paste> {
    let active = state.get(&id)?;
    let (formats, mut data) = on_ui(&window, |hwnd| {
        let formats = platform::formats()?;
        let data = platform::read(hwnd, formats)?;
        if formats.stamp != platform::stamp() {
            return Err(CHANGED.into());
        }
        Ok((formats, data))
    })
    .await?;
    let mut result = Paste {
        files: vec![],
        cut: data.cut,
        text: None,
        image: None,
        remote: None,
        stamp: formats.stamp,
        rejected: vec![],
    };
    if formats.remote {
        let guard = state.remote.lock().map_err(err)?;
        let current = guard
            .as_ref()
            .filter(|c| {
                Some(&c.token) == data.reference.as_ref()
                    && c.created.elapsed() < Duration::from_secs(900)
                    && c.session
                        .upgrade()
                        .is_some_and(|s| Arc::ptr_eq(&s, &active))
            })
            .ok_or("请在原连接内重新复制文件")?;
        result.remote = Some(current.selection.clone());
    } else if formats.files {
        #[cfg(target_os = "linux")]
        if let Some(key) = data.portal.take() {
            let proxy = ashpd::documents::FileTransfer::new()
                .await
                .map_err(|_| INVALID)?;
            let paths = tokio::time::timeout(Duration::from_secs(10), proxy.retrieve_files(&key))
                .await
                .map_err(|_| INVALID)?
                .map_err(|_| INVALID)?;
            data.paths = paths.into_iter().map(PathBuf::from).collect();
        }
        if !(1..=4096).contains(&data.paths.len()) {
            return Err(INVALID.into());
        }
        result.files = files::grant(&state, data.paths, true)?;
        if result.files.is_empty() {
            return Err(INVALID.into());
        }
    } else {
        result.text = data.text.take();
        if formats.image {
            let bytes = tokio::task::spawn_blocking(move || {
                #[cfg(windows)]
                if let Some(dib) = data.dib {
                    return picture::dib(&dib);
                }
                picture::normalize(&data.png.ok_or("无法读取剪贴板图片")?)
            })
            .await
            .map_err(err)??;
            result.image = Some(STANDARD.encode(&bytes));
            result.files.push(files::picture(&state, bytes)?);
        }
    }
    Ok(result)
}
#[tauri::command]
pub async fn copy_remote(
    window: tauri::Window,
    state: State<'_, App>,
    id: String,
    dir: String,
    items: Vec<Entry>,
) -> R<()> {
    let active = state.get(&id)?;
    if !dir.starts_with('/')
        || !(1..=4096).contains(&items.len())
        || items
            .iter()
            .any(|e| (!e.regular && !e.dir) || ease_core::child(&dir, &e.name).is_err())
    {
        return Err("不支持链接或特殊文件".into());
    }
    let token = uuid::Uuid::new_v4().to_string();
    let reference = LocalReference {
        token: token.clone(),
        session: Arc::downgrade(&active),
        created: Instant::now(),
        selection: Selection { dir, items },
    };
    on_ui(&window, move |hwnd| {
        platform::write(hwnd, Export::Remote(token), None)
    })
    .await?;
    *state.remote.lock().map_err(err)? = Some(reference);
    Ok(())
}

#[tauri::command]
pub async fn copy_downloads(
    window: tauri::Window,
    state: State<'_, App>,
    tokens: Vec<String>,
    expected: Option<u64>,
) -> R<usize> {
    if !(1..=4096).contains(&tokens.len()) {
        return Err("没有可复制的下载".into());
    }
    let paths: Vec<_> = {
        let records = state.downloads.lock().map_err(err)?;
        tokens
            .iter()
            .filter_map(|key| records.get(key).cloned())
            .collect()
    };
    let paths = paths
        .into_iter()
        .filter(|path| files::inspect(path).is_ok())
        .collect::<Vec<_>>();
    let n = paths.len();
    if n == 0 {
        return Err("下载文件已移动或删除".into());
    }
    on_ui(&window, move |hwnd| {
        platform::write(hwnd, Export::Files(paths), expected)
    })
    .await?;
    Ok(n)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_local_file_urls() {
        for uri in [
            "file://server/share/file",
            "https://example.org/demo",
            "file:////server/share",
            "file://localhost//server/share",
            "file:///%2fserver/share",
            "file:///tmp/a%00b",
            "file:///tmp/name?x",
        ] {
            assert!(file_url(uri).is_err(), "unexpected path: {uri}");
        }
        let uri = if cfg!(windows) {
            "file:///C:/tmp/a%20b"
        } else {
            "file:///tmp/a%20b"
        };
        assert_eq!(file_url(uri).unwrap().file_name().unwrap(), "a b");
    }

    // Exercise the real clipboard only in an isolated, disposable CI desktop.
    #[test]
    #[ignore = "disposable CI clipboard only"]
    fn isolated_clipboard() {
        if std::env::var("EASE_DISPOSABLE_DESKTOP").as_deref() != Ok("1") {
            return;
        }
        #[cfg(target_os = "linux")]
        gtk::init().unwrap();
        let owner = platform::test_owner();
        let folder = tempfile::tempdir().unwrap();
        let paths = vec![
            folder.path().join("你好 1.txt"),
            folder.path().join("second"),
        ];
        std::fs::write(&paths[0], b"example").unwrap();
        std::fs::create_dir(&paths[1]).unwrap();
        platform::write(owner, Export::Files(paths.clone()), None).unwrap();
        let f = platform::formats().unwrap();
        assert!(f.files);
        assert_eq!(platform::read(owner, f).unwrap().paths, paths);
        let token = uuid::Uuid::new_v4().to_string();
        platform::write(owner, Export::Remote(token.clone()), None).unwrap();
        let f = platform::formats().unwrap();
        assert!(f.remote);
        assert_eq!(platform::read(owner, f).unwrap().reference, Some(token));
        assert!(
            platform::write(owner, Export::Files(paths), Some(f.stamp.wrapping_add(42))).is_err()
        );
    }
}
