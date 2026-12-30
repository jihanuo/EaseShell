use super::{err, App, R};
use ease_core::{child, Transfer};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::{atomic::AtomicBool, Arc},
    time::{Duration, Instant},
};
use tauri::{ipc::Channel, Emitter, State};
#[derive(Clone)]
pub struct Grant {
    path: PathBuf,
    upload: bool,
    issued: Instant,
    target: Option<(String, String, String)>,
    session: Option<std::sync::Weak<crate::Active>>,
    image: Option<Arc<Vec<u8>>>,
    #[cfg(target_os = "android")]
    document: Option<Arc<tempfile::TempDir>>,
}
#[derive(Clone, Serialize)]
pub struct Choice {
    token: String,
    name: String,
    dir: bool,
    size: u64,
    modified: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rejected: Option<String>,
}
fn local_name(p: &Path) -> R<String> {
    let n = p
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("不支持此文件名")?;
    valid(n)?;
    Ok(n.to_string())
}
pub(crate) fn valid(n: &str) -> R<()> {
    child("/", n).map_err(err)?;
    let base = n
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    if n.contains([':', '*', '?', '"', '|', '<', '>'])
        || n.contains(char::is_control)
        || n.ends_with([' ', '.'])
        || matches!(
            base.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        || ((base.starts_with("COM") || base.starts_with("LPT")) && base.chars().count() == 4)
    {
        return Err("文件名不适合本地保存".into());
    }
    Ok(())
}
pub(crate) fn inspect(p: &Path) -> R<std::fs::Metadata> {
    if !p.is_absolute()
        || p.components()
            .any(|x| matches!(x, std::path::Component::ParentDir))
    {
        return Err("文件路径无效".into());
    }
    #[cfg(windows)]
    if !matches!(p.components().next(),Some(std::path::Component::Prefix(prefix)) if matches!(prefix.kind(),std::path::Prefix::Disk(_)|std::path::Prefix::VerbatimDisk(_)))
    {
        return Err("请选择本机文件".into());
    }
    let m = p.symlink_metadata().map_err(err)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & (0x400 | 0x1000 | 0x40000 | 0x400000) != 0 {
            return Err("跳过重解析点".into());
        }
    }
    if !m.is_file() && !m.is_dir() {
        return Err("不支持链接或特殊文件".into());
    }
    Ok(m)
}
pub(crate) fn grant(state: &App, paths: Vec<PathBuf>, upload: bool) -> R<Vec<Choice>> {
    if paths.len() > 4096 {
        return Err("一次最多选择 4096 项".into());
    }
    let mut items = Vec::new();
    let mut issued = Vec::new();
    for path in paths {
        let (name, meta) = if upload {
            match local_name(&path).and_then(|name| inspect(&path).map(|meta| (name, Some(meta)))) {
                Ok(item) => item,
                Err(e) => {
                    items.push(Choice {
                        token: String::new(),
                        name: path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                        dir: false,
                        size: 0,
                        modified: None,
                        rejected: Some(e),
                    });
                    continue;
                }
            }
        } else {
            (
                path.file_name()
                    .unwrap_or(path.as_os_str())
                    .to_string_lossy()
                    .into_owned(),
                None,
            )
        };
        let token = uuid::Uuid::new_v4().to_string();
        issued.push((
            token.clone(),
            Grant {
                path,
                upload,
                issued: Instant::now(),
                target: None,
                session: None,
                image: None,
                #[cfg(target_os = "android")]
                document: None,
            },
        ));
        items.push(Choice {
            token,
            name,
            rejected: None,
            dir: meta.as_ref().is_some_and(|m| m.is_dir()),
            modified: meta
                .as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|t| t.as_secs()),
            size: meta.map_or(0, |m| m.len()),
        });
    }
    let mut table = state.grants.lock().map_err(err)?;
    table.retain(|_, g| g.issued.elapsed() < Duration::from_secs(3600));
    table.extend(issued);
    Ok(items)
}

pub(crate) fn picture(state: &App, bytes: Vec<u8>) -> R<Choice> {
    let token = uuid::Uuid::new_v4().to_string();
    let name = format!("screenshot-{}.png", &token[..8]);
    let size = bytes.len() as u64;
    let mut table = state.grants.lock().map_err(err)?;
    table.retain(|_, g| g.issued.elapsed() < Duration::from_secs(3600));
    if table
        .values()
        .filter_map(|g| g.image.as_ref())
        .map(|v| v.len())
        .sum::<usize>()
        + bytes.len()
        > 64 * 1024 * 1024
    {
        return Err("请先完成当前图片传输".into());
    }
    table.insert(
        token.clone(),
        Grant {
            path: PathBuf::new(),
            upload: true,
            issued: Instant::now(),
            target: None,
            session: None,
            image: Some(Arc::new(bytes)),
            #[cfg(target_os = "android")]
            document: None,
        },
    );
    Ok(Choice {
        token,
        name,
        dir: false,
        size,
        modified: None,
        rejected: None,
    })
}
pub fn drag(window: &tauri::Window, state: &App, e: &tauri::DragDropEvent) {
    let (pos, paths) = match e {
        tauri::DragDropEvent::Enter { paths, position } => {
            let _ = window.emit("ease-enter", paths.len());
            (position, None)
        }
        tauri::DragDropEvent::Over { position } => (position, None),
        tauri::DragDropEvent::Drop { paths, position } => (position, Some(paths.clone())),
        _ => {
            let _ = window.emit("ease-leave", ());
            return;
        }
    };
    let scale = window.scale_factor().unwrap_or(1.);
    let items = paths.map(|p| grant(state, p, true));
    let _ = window.emit("ease-drag", (pos.x / scale, pos.y / scale, items));
}
#[cfg(windows)]
#[tauri::command]
pub async fn drop_target(state: State<'_, App>, count: usize) -> R<Vec<Choice>> {
    if !(1..=4096).contains(&count) {
        return Err("一次最多下载 4096 项".into());
    }
    let folder = crate::desktop::destination().await?;
    grant(&state, vec![folder; count], false)
}
#[cfg(target_os = "android")]
#[tauri::command]
pub async fn choose(
    state: State<'_, App>,
    docs: State<'_, super::documents::Documents>,
    kind: String,
    count: usize,
) -> R<Vec<Choice>> {
    let upload = match kind.as_str() {
        "upload" | "shared" => true,
        "download" if count == 1 => false,
        _ => return Err("手机端每次请选择一个普通文件".into()),
    };
    let temp = Arc::new(docs.stage()?);
    let (name, local) = if upload {
        let Some(name) = docs.read(&temp, kind == "shared").await? else {
            return Ok(vec![]);
        };
        valid(&name)?;
        (name, temp.path().join("payload"))
    } else {
        ("".to_string(), temp.path().to_owned())
    };
    let mut items = grant(&state, vec![local], upload)?;
    for item in &mut items {
        item.name = name.clone();
        let mut table = state.grants.lock().map_err(err)?;
        let entry = table.get_mut(&item.token).ok_or("授权已失效")?;
        entry.document = Some(temp.clone());
    }
    Ok(items)
}
#[cfg(desktop)]
#[tauri::command]
pub async fn choose(
    state: State<'_, App>,
    db: State<'_, super::Store>,
    kind: String,
    count: usize,
) -> R<Vec<Choice>> {
    let title = match (kind.as_str(), db.english()) {
        ("upload", true) => "Choose files to upload",
        ("upload", false) => "选择要上传的文件",
        ("folder", true) => "Choose a folder to upload",
        ("folder", false) => "选择要上传的文件夹",
        ("download", true) => "Choose a download folder",
        ("download", false) => "选择下载位置",
        _ => return Err("无效操作".into()),
    };
    let picker = rfd::AsyncFileDialog::new().set_title(title);
    let paths: Vec<PathBuf> = if kind == "upload" {
        picker
            .pick_files()
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|f| f.path().to_owned())
            .collect()
    } else {
        picker
            .pick_folder()
            .await
            .into_iter()
            .map(|f| f.path().to_owned())
            .collect()
    };
    let paths = if kind == "download" {
        paths.into_iter().cycle().take(count.min(4096)).collect()
    } else {
        paths
    };
    grant(&state, paths, kind != "download")
}
#[tauri::command]
pub fn release(state: State<App>, token: String) {
    state.grants.lock().unwrap().remove(&token);
    state.downloads.lock().unwrap().remove(&token);
}

#[derive(Serialize)]
pub struct Existing {
    name: String,
    dir: bool,
    size: Option<u64>,
    modified: Option<u64>,
}

#[tauri::command]
pub fn conflicts(state: State<App>, token: String, names: Vec<String>) -> R<Vec<Existing>> {
    let g = state
        .grants
        .lock()
        .map_err(err)?
        .get(&token)
        .cloned()
        .ok_or("授权已过期")?;
    if g.upload || g.issued.elapsed() > Duration::from_secs(3600) {
        return Err("请选择下载目录".into());
    }
    let mut hits = Vec::new();
    for name in names {
        valid(&name)?;
        match g.path.join(&name).symlink_metadata() {
            Ok(m) => hits.push(Existing {
                name,
                dir: m.is_dir(),
                size: m.is_file().then_some(m.len()),
                modified: m
                    .modified()
                    .ok()
                    .and_then(|v| v.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|v| v.as_secs()),
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(err(e)),
        }
    }
    Ok(hits)
}

#[tauri::command]
pub fn reveal(state: State<App>, token: String) -> R<()> {
    let downloaded = state
        .downloads
        .lock()
        .map_err(err)?
        .get(&token)
        .cloned()
        .ok_or("下载位置已释放")?;
    let folder = downloaded.parent().ok_or("下载位置无效")?;
    if !folder.is_dir() {
        return Err("下载目录已不存在".into());
    }
    #[cfg(windows)]
    let opener =
        std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or("无法定位资源管理器")?)
            .join("explorer.exe");
    #[cfg(target_os = "macos")]
    let opener = "open";
    #[cfg(target_os = "linux")]
    let opener = "xdg-open";
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    {
        std::process::Command::new(opener)
            .arg(folder)
            .spawn()
            .map_err(err)?;
        Ok(())
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    Err("当前平台不支持打开目录".into())
}

#[derive(Serialize, Debug)]
pub struct Receipt {
    name: String,
    count: usize,
    skipped: bool,
}

#[derive(serde::Deserialize, Clone)]
pub struct Request {
    id: String,
    token: String,
    dir: String,
    name: String,
    skip: bool,
}
pub struct TransferControl {
    pause: ease_core::Pause,
    cancel: Arc<AtomicBool>,
}
#[tauri::command]
pub fn control_transfer(state: State<App>, token: String, action: String) -> R<()> {
    let controls = state.controls.lock().map_err(err)?;
    let control = controls.get(&token).ok_or("任务已结束")?;
    match action.as_str() {
        "pause" => control.pause.request(true),
        "resume" => control.pause.request(false),
        "cancel" => control
            .cancel
            .store(true, std::sync::atomic::Ordering::Relaxed),
        _ => return Err("无效操作".into()),
    }
    Ok(())
}
type Progress = Channel<(u64, u64, &'static str)>;
#[tauri::command]
pub fn bind_transfers(state: State<App>, id: String, requests: Vec<Request>) -> R<()> {
    bind(&state, &id, &requests)
}
fn bind(state: &App, id: &str, requests: &[Request]) -> R<()> {
    if !(1..=4096).contains(&requests.len()) {
        return Err("请选择 1 至 4096 项".into());
    }
    let active = state.get(id)?;
    let mut table = state.grants.lock().map_err(err)?;
    let mut tokens = std::collections::HashSet::new();
    for r in requests {
        if r.id != id
            || !r.dir.starts_with('/')
            || r.dir.contains(char::is_control)
            || !tokens.insert(&r.token)
        {
            return Err("目标已变化，请重新选择文件".into());
        }
        valid(&r.name)?;
        let g = table.get(&r.token).ok_or("授权已失效")?;
        if g.target.is_some() || g.issued.elapsed() > Duration::from_secs(3600) {
            return Err("授权已使用".into());
        }
        if g.image.is_some() && !r.name.to_ascii_lowercase().ends_with(".png") {
            return Err("请使用 PNG 文件名".into());
        }
        if let Some(session) = &g.session {
            if !session.ptr_eq(&Arc::downgrade(&active)) {
                return Err("连接已失效".into());
            }
        }
    }
    for r in requests {
        let g = table.get_mut(&r.token).ok_or("授权已失效")?;
        g.target = Some((id.to_owned(), r.dir.clone(), r.name.clone()));
        g.session = Some(Arc::downgrade(&active));
    }
    Ok(())
}
#[tauri::command]
pub async fn transfer(
    state: State<'_, App>,
    req: Request,
    progress: Progress,
    app: tauri::AppHandle,
) -> R<Receipt> {
    if !state
        .grants
        .lock()
        .map_err(err)?
        .get(&req.token)
        .is_some_and(|g| g.target.is_some())
    {
        return Err("授权已失效".into());
    }
    #[cfg(desktop)]
    {
        let _ = app;
        run(&state, req, progress).await
    }
    #[cfg(target_os = "android")]
    {
        use tauri::Manager;
        let docs = app.state::<super::documents::Documents>();
        let g = state
            .grants
            .lock()
            .map_err(err)?
            .get(&req.token)
            .cloned()
            .ok_or("授权已失效")?;
        let temp = g.document.ok_or("授权已失效")?;
        if !g.upload && g.path != temp.path() {
            return Err("授权已失效".into());
        }
        let marker = docs.begin()?;
        let token = req.token.clone();
        let mut result = run(&state, req, progress.clone()).await;
        if !g.upload {
            state.downloads.lock().map_err(err)?.remove(&token);
            if let Ok(receipt) = &mut result {
                if !receipt.skipped {
                    let _ = progress.send((0, 0, "saving"));
                    match docs.save(&temp, &receipt.name).await {
                        Ok(name) => receipt.name = name,
                        Err(e) => result = Err(e),
                    }
                }
            }
        }
        if result.is_err() {
            state.grants.lock().map_err(err)?.remove(&token);
        }
        let _ = std::fs::remove_file(marker);
        result
    }
}
async fn run(state: &App, req: Request, progress: Progress) -> R<Receipt> {
    let a = state.get(&req.id)?;
    valid(&req.name)?;
    let g = {
        let mut grants = state.grants.lock().map_err(err)?;
        let grant = grants.get_mut(&req.token).ok_or("授权已失效")?;
        let session = Arc::downgrade(&a);
        if !grant
            .session
            .get_or_insert_with(|| session.clone())
            .ptr_eq(&session)
        {
            return Err("连接已失效".into());
        }
        let target = (req.id.clone(), req.dir.clone(), req.name.clone());
        if grant.target.get_or_insert_with(|| target.clone()) != &target {
            return Err("目标已变化，请重新选择文件".into());
        }
        grant.clone()
    };
    if g.issued.elapsed() > Duration::from_secs(3600) {
        return Err("请重新选择".into());
    }
    let stop = Arc::new(AtomicBool::new(false));
    {
        let mut busy = a.cancel.lock().map_err(err)?;
        if busy.is_some() {
            return Err("已有任务".into());
        }
        state
            .grants
            .lock()
            .map_err(err)?
            .remove(&req.token)
            .ok_or("授权已使用")?;
        *busy = Some(stop.clone());
    }
    let retry_grant = g.clone();
    let token = req.token.clone();
    let channel = progress.clone();
    let control = Arc::new(TransferControl {
        cancel: stop.clone(),
        pause: ease_core::Pause::new(move |event| {
            let _ = channel.send((0, 0, event));
        })
        .resumable(format!(
            "{}:{}:{}",
            req.id,
            a.profile.as_ref().map_or(0, |h| h.revision),
            a.ssh.peer_key()
        )),
    });
    state
        .controls
        .lock()
        .map_err(err)?
        .insert(token.clone(), control.clone());
    let folder = (!g.upload).then(|| g.path.clone());
    let result = async {
        let s = a.ssh.sftp().await.map_err(err)?;
        if !req.dir.starts_with('/') || s.canonicalize(&req.dir).await.map_err(err)? != req.dir {
            return Err("目录已变化，请重新选择".into());
        }
        let clock = std::sync::Mutex::new(Instant::now());
        let job = Transfer {
            pause: Some(&control.pause),
            cancel: &stop,
            progress: &|n, t| {
                let mut prev = clock.lock().unwrap();
                if n == t || prev.elapsed().as_millis() >= 100 {
                    let _ = progress.send((n, t, "bytes"));
                    *prev = Instant::now();
                }
            },
        };
        let original = req.name.clone();
        let mut name = original.clone();
        let mut i = 1;
        loop {
            let exists = if g.upload {
                s.try_exists(child(&req.dir, &name).map_err(err)?)
                    .await
                    .map_err(err)?
            } else {
                match g.path.join(&name).symlink_metadata() {
                    Ok(_) => true,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
                    Err(e) => return Err(err(e)),
                }
            };
            if !exists {
                break;
            }
            if req.skip {
                return Ok(Receipt {
                    name,
                    count: 0,
                    skipped: true,
                });
            }
            if stop.load(std::sync::atomic::Ordering::Relaxed) {
                return Err("传输已取消".into());
            }
            if i > 999 {
                return Err("重名文件过多".into());
            }
            let f = Path::new(&original);
            let stem = f.file_stem().unwrap().to_string_lossy();
            let ext = f
                .extension()
                .map(|x| format!(".{}", x.to_string_lossy()))
                .unwrap_or_default();
            name = format!("{stem} ({i}){ext}");
            i += 1;
        }
        if let Some(image) = g.image {
            job.upload_bytes(&s, &image, &req.dir, &name)
                .await
                .map_err(err)?;
            let _ = s.close().await;
            return Ok(Receipt {
                name,
                count: 1,
                skipped: false,
            });
        }
        let local = if g.upload { g.path } else { g.path.join(&name) };
        let top = if g.upload { name.clone() } else { req.name };
        let mut stack = vec![(local, req.dir, top)];
        let mut count = 0;
        let mut errors = 0;
        let mut first = None;
        let mut failed = |reason: String| {
            errors += 1;
            if first.is_none() {
                first = Some(reason)
            }
        };
        while let Some((local, parent, leaf)) = stack.pop() {
            if stop.load(std::sync::atomic::Ordering::Relaxed) {
                return Err("传输已取消".into());
            }
            let item: R<()> = async {
                let remote = child(&parent, &leaf).map_err(err)?;
                if g.upload {
                    if inspect(&local)?.is_dir() {
                        s.create_dir(&remote).await.map_err(err)?;
                        for item in local.read_dir().map_err(err)? {
                            let p = match item {
                                Ok(i) => i.path(),
                                Err(e) => {
                                    failed(err(e));
                                    continue;
                                }
                            };
                            match local_name(&p) {
                                Ok(n) => stack.push((p, remote.clone(), n)),
                                Err(e) => failed(e),
                            }
                        }
                    } else {
                        if let Err(e) = job.upload(&s, &local, &parent, &leaf).await {
                            let reason = err(e);
                            if !reason.contains("核对")
                                || reason.contains("续传")
                                || !job
                                    .matches_upload(&a.ssh, &local, &remote)
                                    .await
                                    .unwrap_or(false)
                            {
                                return Err(reason);
                            }
                        }
                        count += 1;
                    }
                } else {
                    // Unix file types are mutually exclusive. Check the complete type
                    // on every step, even if the directory listing called this a file.
                    let kind = s.symlink_metadata(&remote).await.map_err(err)?.file_type();
                    if cfg!(target_os = "android") && !kind.is_file() {
                        return Err("手机端每次请选择一个普通文件".into());
                    }
                    if kind.is_dir() {
                        let children = ease_core::list(&s, &remote).await.map_err(err)?;
                        std::fs::create_dir(&local).map_err(err)?;
                        for item in children {
                            if let Err(e) = valid(&item.name) {
                                failed(e);
                                continue;
                            }
                            if !item.dir && !item.regular {
                                failed("不支持链接或特殊文件".into());
                                continue;
                            }
                            stack.push((local.join(&item.name), remote.clone(), item.name))
                        }
                    } else if kind.is_file() {
                        // Android's fresh app-private directory is already a staging
                        // area. Only the system picker can publish the checked file.
                        #[cfg(target_os = "android")]
                        job.stage_download(&s, &remote, &local).await.map_err(err)?;
                        #[cfg(not(target_os = "android"))]
                        job.download(&s, &remote, &local).await.map_err(err)?;
                        count += 1
                    } else {
                        return Err("不支持链接或特殊文件".into());
                    }
                }
                Ok(())
            }
            .await;
            if let Err(reason) = item {
                if reason.contains("核对") || reason.contains("取消") || a.ssh.is_closed() {
                    return Err(reason);
                }
                failed(reason);
            }
        }
        let _ = s.close().await;
        if let Some(reason) = first {
            if count == 0 && errors == 1 {
                return Err(reason);
            }
            return Err(format!(
                "部分完成 · {count} / {} · {reason}",
                count + errors
            ));
        }
        Ok(Receipt {
            name,
            count,
            skipped: false,
        })
    }
    .await;
    state.controls.lock().map_err(err)?.remove(&token);
    *a.cancel.lock().map_err(err)? = None;
    if let Ok(receipt) = &result {
        if let Some(path) = folder.filter(|_| !receipt.skipped) {
            state
                .downloads
                .lock()
                .map_err(err)?
                .insert(token, path.join(&receipt.name));
        }
    } else if let Err(reason) = &result {
        if !reason.contains("核对")
            && !reason.contains("取消")
            && !reason.starts_with("部分完成")
            && retry_grant.image.is_none()
        {
            state.grants.lock().map_err(err)?.insert(token, retry_grant);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    #[ignore = "run via tests/loopback.py"]
    async fn folder_roundtrip() -> R<()> {
        use std::env::var;
        let root = PathBuf::from(var("EASE_TMP").map_err(err)?);
        let src = root.join("目录");
        let out = root.join("out");
        std::fs::create_dir_all(src.join("空目录")).map_err(err)?;
        std::fs::create_dir(&out).map_err(err)?;
        std::fs::write(src.join("a.txt"), b"same").map_err(err)?;
        let ssh = ease_core::Session::login(
            "127.0.0.1",
            var("EASE_PORT").unwrap().parse().unwrap(),
            "demo",
            var("EASE_FP").unwrap(),
            var("EASE_PASSWORD").unwrap(),
            None,
        )
        .await
        .map_err(err)?;
        let state = App::default();
        state.sessions.lock().unwrap().insert(
            "id".into(),
            Arc::new(crate::Active {
                monitor: Default::default(),
                generation: uuid::Uuid::new_v4(),
                profile: None,
                ssh,
                terms: Default::default(),
                cancel: Default::default(),
            }),
        );
        let bound = crate::configure_forward(
            &state,
            "id".into(),
            Some((
                "127.0.0.1".into(),
                var("EASE_PORT").unwrap().parse().unwrap(),
                0,
            )),
            false,
        )?
        .unwrap();
        assert_eq!(
            ease_core::probe("127.0.0.1", bound).await.map_err(err)?,
            var("EASE_FP").unwrap()
        );
        crate::configure_forward(&state, "id".into(), None, true)?;
        #[cfg(windows)]
        if let Ok(hwnd) = var("EASE_TEST_EXPLORER") {
            let dirs = crate::desktop::test_destinations(hwnd.parse().map_err(err)?)?;
            assert_eq!(dirs[0], root.join("local test"));
            let name = format!("EaseShell-test-{}.txt", uuid::Uuid::new_v4());
            let content = "EaseShell 临时拖放测试".as_bytes();
            std::fs::write(root.join("remote").join(&name), content).map_err(err)?;
            for dir in dirs {
                let path = dir.join(&name);
                assert!(!path.exists());
                let token = grant(&state, vec![dir], false)?.remove(0).token;
                let req = Request {
                    id: "id".into(),
                    dir: "/".into(),
                    name: name.clone(),
                    token,
                    skip: true,
                };
                let receipt = run(&state, req, Channel::new(|_| Ok(()))).await?;
                assert!(!receipt.skipped);
                assert_eq!(std::fs::read(&path).map_err(err)?, content);
                std::fs::remove_file(&path).map_err(err)?;
                println!("Native shell target and real SFTP download verified");
            }
        }
        // An old, non-canonical parent must not be resolved to another target at execution.
        let stale = Request {
            id: "id".into(),
            dir: "/.".into(),
            name: "stale.png".into(),
            token: picture(&state, b"sample".to_vec())?.token,
            skip: false,
        };
        bind(&state, "id", std::slice::from_ref(&stale))?;
        assert_eq!(
            run(&state, stale, Channel::new(|_| Ok(())))
                .await
                .err()
                .as_deref(),
            Some("目录已变化，请重新选择")
        );
        assert!(!root.join("remote/stale.png").exists());
        // A clipboard image has no source path or persistent local copy.
        let img = picture(&state, b"sample image bytes".to_vec())?;
        let req = Request {
            id: "id".into(),
            dir: "/".into(),
            name: "截图.png".into(),
            token: img.token,
            skip: false,
        };
        assert!(bind(&state, "id", &[req.clone(), req.clone()]).is_err());
        bind(&state, "id", std::slice::from_ref(&req))?;
        assert!(bind(&state, "id", std::slice::from_ref(&req)).is_err());
        let mut changed = req.clone();
        changed.dir = "/somewhere".into();
        assert!(run(&state, changed, Channel::new(|_| Ok(())))
            .await
            .is_err());
        run(&state, req, Channel::new(|_| Ok(()))).await?;
        assert_eq!(
            std::fs::read(root.join("remote/截图.png")).map_err(err)?,
            b"sample image bytes"
        );
        let original = src.join("带 空格'文件.txt");
        std::fs::write(&original, b"abc").map_err(err)?;
        let item = grant(&state, vec![original.clone()], true)?.remove(0);
        let req = Request {
            id: "id".into(),
            dir: "/".into(),
            name: item.name,
            token: item.token,
            skip: false,
        };
        std::fs::remove_file(&original).map_err(err)?;
        assert!(run(&state, req.clone(), Channel::new(|_| Ok(())))
            .await
            .is_err());
        let mut changed = req.clone();
        changed.dir = "/logs".into();
        assert!(run(&state, changed, Channel::new(|_| Ok(())))
            .await
            .unwrap_err()
            .contains("目标已变化"));
        std::fs::write(&original, b"abc").map_err(err)?;
        run(&state, req.clone(), Channel::new(|_| Ok(()))).await?;
        assert!(!state.grants.lock().unwrap().contains_key(&req.token));
        let mut skip = req.clone();
        skip.token = grant(&state, vec![original.clone()], true)?.remove(0).token;
        skip.skip = true;
        std::fs::write(&original, b"changed").map_err(err)?;
        assert!(run(&state, skip, Channel::new(|_| Ok(()))).await?.skipped);
        assert_eq!(
            std::fs::read(root.join("remote").join(&req.name)).map_err(err)?,
            b"abc"
        );
        for n in 0..100 {
            std::fs::write(src.join(format!("样本 {n}.bin")), vec![n as u8; n]).map_err(err)?;
        }
        for up in [true, false, false] {
            let start = Instant::now();
            let item =
                grant(&state, vec![if up { src.clone() } else { out.clone() }], up)?.remove(0);
            let req = Request {
                id: "id".into(),
                dir: "/".into(),
                name: "目录".into(),
                skip: false,
                token: item.token.clone(),
            };
            run(&state, req, Channel::new(|_| Ok(()))).await?;
            println!(
                "Folder with 100 generated small files, upload={up}, elapsed_ms={}",
                start.elapsed().as_millis()
            );
            assert!(!state.grants.lock().unwrap().contains_key(&item.token));
        }
        for folder in ["目录", "目录 (1)"] {
            assert!(out.join(folder).join("空目录").is_dir());
            for n in 0..100 {
                assert_eq!(
                    std::fs::read(out.join(folder).join(format!("样本 {n}.bin"))).map_err(err)?,
                    vec![n as u8; n]
                );
            }
            assert_eq!(
                std::fs::read(out.join(folder).join("a.txt")).map_err(err)?,
                b"same"
            );
        }
        // A failed child must not be reported as a successful folder, keep a
        // temporary file, or tie up the host's next transfer.
        let remote = root.join("remote");
        let restricted = root.join("restricted");
        std::fs::create_dir(&restricted).map_err(err)?;
        std::fs::write(restricted.join("note.txt"), b"sample").map_err(err)?;
        let denied = remote.join("deny-child");
        std::fs::write(&denied, []).map_err(err)?;
        let upload = Request {
            id: "id".into(),
            dir: "/".into(),
            name: "restricted".into(),
            token: grant(&state, vec![restricted], true)?.remove(0).token,
            skip: false,
        };
        assert!(run(&state, upload.clone(), Channel::new(|_| Ok(())))
            .await
            .is_err());
        std::fs::remove_file(denied).map_err(err)?;
        assert_eq!(
            std::fs::read_dir(remote.join("restricted"))
                .map_err(err)?
                .count(),
            0
        );
        assert!(state.controls.lock().unwrap().is_empty());
        let receipt = run(&state, upload, Channel::new(|_| Ok(()))).await?;
        assert_eq!(receipt.count, 1);
        assert_eq!(
            std::fs::read(remote.join("restricted (1)").join("note.txt")).map_err(err)?,
            b"sample"
        );

        let marker = remote.join("simulate-link");
        std::fs::write(&marker, []).map_err(err)?;
        std::fs::create_dir(remote.join("linked")).map_err(err)?;
        std::fs::write(remote.join("linked").join("alias"), b"x").map_err(err)?;
        std::fs::write(remote.join("linked").join("plain.txt"), b"y").map_err(err)?;
        let download = Request {
            id: "id".into(),
            dir: "/".into(),
            name: "linked".into(),
            token: grant(&state, vec![out.clone()], false)?.remove(0).token,
            skip: false,
        };
        let failure = run(&state, download.clone(), Channel::new(|_| Ok(())))
            .await
            .unwrap_err();
        std::fs::remove_file(marker).map_err(err)?;
        assert!(failure.contains("不支持链接"), "{failure}");
        assert!(failure.starts_with("部分完成"), "{failure}");
        assert!(out.join("linked").join("plain.txt").is_file());
        assert!(!out.join("linked").join("alias").exists());
        assert!(!state
            .downloads
            .lock()
            .unwrap()
            .contains_key(&download.token));
        assert!(state.controls.lock().unwrap().is_empty());
        Ok(())
    }
    #[test]
    fn names() {
        for n in ["..", "a/b", "NUL.txt", "x:zone", "x.", "COM1"] {
            assert!(valid(n).is_err())
        }
        assert!(valid("中文 文件.txt").is_ok());
    }
}
