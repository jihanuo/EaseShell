#[cfg(windows)]
mod desktop;
#[cfg(target_os = "android")]
mod documents;
mod exchange;
mod files;
#[cfg(desktop)]
mod folder_sync;
mod import;
mod library;
mod storage;
mod terminal;
mod updates;
use ease_core::{Authentication, Entry, Session};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};
use storage::{Host, Store};
use tauri::{Manager, State};
use tokio::{
    sync::mpsc,
    time::{timeout, Duration},
};
type R<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
struct Active {
    monitor: tokio::sync::Mutex<()>,
    generation: uuid::Uuid,
    profile: Option<Host>,
    ssh: Session,
    terms: Mutex<HashMap<String, mpsc::Sender<terminal::Input>>>,
    cancel: Mutex<Option<Arc<AtomicBool>>>,
}
#[derive(Default)]
struct App {
    routes: Mutex<HashMap<String, (String, uuid::Uuid)>>,
    tunnels: Mutex<HashMap<String, (u16, tokio::task::JoinHandle<()>)>>,
    #[cfg(windows)]
    instance_lock: Mutex<Option<std::fs::File>>,
    launching: tokio::sync::Mutex<()>,
    initial_host: Mutex<Option<String>>,
    searches: Mutex<HashMap<String, (String, Arc<AtomicBool>)>>,
    temporary: Mutex<HashMap<String, Host>>,
    remote: Mutex<Option<exchange::LocalReference>>,
    unsaved: AtomicBool,
    picked_key: Mutex<Option<String>>,
    #[cfg(desktop)]
    import_preview: Mutex<Vec<import::Profile>>,
    probes: Mutex<HashMap<String, (i64, ease_core::Identity)>>,
    sessions: Mutex<HashMap<String, Arc<Active>>>,
    downloads: Mutex<HashMap<String, std::path::PathBuf>>,
    grants: Mutex<HashMap<String, files::Grant>>,
    controls: Mutex<HashMap<String, Arc<files::TransferControl>>>,
}
impl App {
    fn jump(&self, id: &str) -> R<Option<Arc<Active>>> {
        let Some((via, generation)) = self.routes.lock().map_err(err)?.get(id).cloned() else {
            return Ok(None);
        };
        let a = self.get(&via)?;
        if generation != a.generation || a.ssh.is_closed() {
            return Err("请重新选择跳板机".into());
        }
        Ok(Some(a))
    }
    fn profile(&self, db: &Store, id: &str) -> R<Host> {
        if id.starts_with("temp:") {
            return self
                .temporary
                .lock()
                .map_err(err)?
                .get(id)
                .cloned()
                .ok_or("临时连接已关闭".into());
        }
        db.get(id)
    }
    fn get(&self, id: &str) -> R<Arc<Active>> {
        self.sessions
            .lock()
            .map_err(err)?
            .get(id)
            .cloned()
            .ok_or("连接已失效".into())
    }
    fn idle(&self, id: &str) -> R<()> {
        if self.get(id).is_ok() {
            Err("请先断开该主机的连接".into())
        } else {
            Ok(())
        }
    }
}
#[tauri::command]
fn workspace(db: State<Store>) -> R<storage::Snapshot> {
    db.snapshot()
}
#[tauri::command]
fn temporary_host(state: State<App>, db: State<Store>, host: Host) -> R<Host> {
    let mut host = Store::normalize(host)?;
    if host.key_path.is_some() || !host.id.is_empty() {
        return Err("请先保存主机，再关联私钥".into());
    }
    host.group.clear();
    host.pinned = false;
    host.last_used = 0;
    host.revision = 1;
    host.id = format!("temp:{}", uuid::Uuid::new_v4());
    host.production |= db
        .snapshot()?
        .hosts
        .iter()
        .any(|h| h.production && host.address == h.address && host.port == h.port);
    state
        .temporary
        .lock()
        .map_err(err)?
        .insert(host.id.clone(), host.clone());
    Ok(host)
}
#[tauri::command]
fn discard_temporary(state: State<App>, id: String) -> R<()> {
    if !id.starts_with("temp:") {
        return Err("无效操作".into());
    }
    state.idle(&id)?;
    state.temporary.lock().map_err(err)?.remove(&id);
    state.probes.lock().map_err(err)?.remove(&id);
    Ok(())
}
#[tauri::command]
fn save_host(db: State<Store>, state: State<App>, host: Host) -> R<String> {
    state.idle(&host.id)?;
    if let Some(path) = host.key_path.as_ref() {
        if state.picked_key.lock().map_err(err)?.as_ref() != Some(path)
            && (host.id.is_empty() || db.get(&host.id)?.key_path.as_ref() != Some(path))
        {
            return Err("请用文件选择器指定私钥".into());
        }
    }
    let id = db.save(host)?;
    state.picked_key.lock().map_err(err)?.take();
    state.probes.lock().map_err(err)?.remove(&id);
    Ok(id)
}
#[cfg(desktop)]
#[tauri::command]
async fn choose_key(state: State<'_, App>, db: State<'_, Store>) -> R<Option<String>> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_title(if db.english() {
            "Select private key"
        } else {
            "选择私钥文件"
        })
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let path = file.path().to_str().ok_or("文件路径无效")?.to_owned();
    let meta = std::fs::metadata(&path).map_err(err)?;
    if !meta.is_file() || meta.len() > 1024 * 1024 {
        return Err("请检查私钥文件".into());
    }
    *state.picked_key.lock().map_err(err)? = Some(path.clone());
    Ok(Some(path))
}
#[tauri::command]
async fn agent_keys() -> R<Vec<(String, String)>> {
    timeout(Duration::from_secs(5), ease_core::agent_identities())
        .await
        .map_err(err)?
        .map_err(err)
}
#[tauri::command]
fn pin_host(db: State<Store>, id: String, pinned: bool) -> R<()> {
    db.pin(&id, pinned)
}
#[tauri::command]
fn edit_group(db: State<Store>, old: String, new: String) -> R<()> {
    db.group(&old, &new)
}
#[tauri::command]
fn save_layout(db: State<Store>, layout: storage::Layout) -> R<()> {
    db.layout(&layout)
}
#[tauri::command]
fn preference(
    db: State<Store>,
    theme: String,
    compact: bool,
    terminal_theme: String,
    reading: storage::Reading,
    behavior: storage::Behavior,
) -> R<()> {
    db.preference(&theme, compact, &terminal_theme, &reading, &behavior)
}
#[tauri::command]
fn manage(db: State<Store>, state: State<App>, id: String, action: String) -> R<()> {
    let h = db.get(&id)?;
    if action == "forget" {
        return storage::forget(&h.id);
    }
    state.idle(&id)?;
    match action.as_str() {
        "delete" => {
            storage::forget(&id)?;
            db.0.lock()
                .map_err(err)?
                .execute("DELETE FROM host WHERE id=?", [id])
                .map_err(err)?;
            Ok(())
        }
        "reset" => {
            for v in db
                .snapshot()?
                .hosts
                .iter()
                .filter(|v| v.address == h.address && v.port == h.port)
            {
                state.idle(&v.id)?
            }
            for v in state
                .temporary
                .lock()
                .map_err(err)?
                .values()
                .filter(|v| v.address == h.address && v.port == h.port)
            {
                state.idle(&v.id)?
            }
            db.reset(&h)
        }
        _ => Err("无效操作".into()),
    }
}
#[tauri::command]
async fn probe(
    state: State<'_, App>,
    db: State<'_, Store>,
    id: String,
    via: Option<String>,
) -> R<(String, bool, bool)> {
    state.probes.lock().map_err(err)?.remove(&id);
    let h = state.profile(&db, &id)?;
    if let Some(via) = via {
        if via == id {
            return Err("请选择其他主机".into());
        }
        let a = state.get(&via)?;
        state
            .routes
            .lock()
            .map_err(err)?
            .insert(id.clone(), (via, a.generation));
    } else {
        state.routes.lock().map_err(err)?.remove(&id);
    }
    let jump = state.jump(&id)?;
    let k = ease_core::identity_via(
        &h.address,
        h.port,
        db.connection_options()?.timeout,
        jump.as_ref().map(|a| &a.ssh),
    )
    .await
    .map_err(err)?;
    if state.profile(&db, &id)? != h {
        return Err("配置已变化，请重新连接".into());
    }
    let trusted = db.check(&h, &k, false)?;
    let stored = trusted
        && !id.starts_with("temp:")
        && h.auth != "agent"
        && storage::read(&h, &k.fingerprint).is_ok();
    let pin = k.fingerprint.clone();
    state
        .probes
        .lock()
        .map_err(err)?
        .insert(id, (h.revision, k));
    Ok((pin, trusted, stored))
}
#[derive(serde::Deserialize)]
struct Login {
    id: String,
    revision: i64,
    pin: String,
    secret: String,
    remember: bool,
    saved: bool,
    accept: bool,
}
#[tauri::command]
async fn connect(
    state: State<'_, App>,
    db: State<'_, Store>,
    login: Login,
    app: tauri::AppHandle,
) -> R<String> {
    #[cfg(desktop)]
    let _ = app;
    let h = state.profile(&db, &login.id)?;
    let _opening = state.launching.try_lock().map_err(|_| "正在连接")?;
    let temporary = h.id.starts_with("temp:");
    if temporary && (login.remember || login.saved) {
        return Err("请先保存主机，再记住凭据".into());
    }
    if let Ok(active) = state.get(&h.id) {
        if !active.ssh.is_closed() || active.cancel.lock().map_err(err)?.is_some() {
            return Err(if active.ssh.is_closed() {
                "请先核对当前传输状态，再重新连接"
            } else {
                "连接已建立，请打开终端"
            }
            .into());
        }
    }
    if h.revision != login.revision {
        return Err("配置已变化，请重新连接".into());
    }
    // The actual SSH handshake verifies the probed key before authentication.
    let k = state
        .probes
        .lock()
        .map_err(err)?
        .get(&h.id)
        .filter(|(rev, _)| *rev == h.revision)
        .map(|(_, k)| k.clone())
        .ok_or("配置已变化，请重新连接")?;
    if k.fingerprint != login.pin {
        return Err("主机身份已变化，已停止连接。请联系管理员确认。".into());
    }
    let trusted = db.check(&h, &k, false)?;
    if !trusted && (!login.accept || login.saved) {
        return Err("请确认是否信任这台主机".into());
    }
    #[cfg(target_os = "android")]
    let document = if h.auth == "key" {
        Some(
            app.state::<documents::Documents>()
                .text()
                .await?
                .ok_or("已取消")?,
        )
    } else {
        None
    };
    #[cfg(desktop)]
    let key = if let Some(p) = &h.key_path {
        Some(std::path::PathBuf::from(p))
    } else if h.auth == "key" {
        Some(
            rfd::AsyncFileDialog::new()
                .set_title(if db.english() {
                    "Select private key"
                } else {
                    "选择私钥文件"
                })
                .pick_file()
                .await
                .ok_or("已取消")?
                .path()
                .to_path_buf(),
        )
    } else {
        None
    };
    if h.auth == "agent" && (login.remember || login.saved || !login.secret.is_empty()) {
        return Err("认证方式无效".into());
    }
    let secret = if login.saved {
        storage::read(&h, &k.fingerprint)?
    } else {
        login.secret
    };
    let save = (!login.saved && login.remember && !secret.is_empty()).then(|| secret.clone());
    let options = db.connection_options()?;
    let method = match h.auth.as_str() {
        "password" => Authentication::Password(secret),
        #[cfg(desktop)]
        "key" => Authentication::File(key.as_deref().ok_or("请选择私钥文件")?, secret),
        #[cfg(target_os = "android")]
        "key" => Authentication::Document(document.as_deref().ok_or("请选择私钥文件")?, secret),
        "agent" => Authentication::Agent(h.agent_id.as_deref().ok_or("请选择 SSH Agent 密钥")?),
        _ => return Err("认证方式无效".into()),
    };
    let jump = state.jump(&h.id)?;
    let ssh = timeout(
        options.timeout + Duration::from_secs(15),
        Session::configured_via(
            &h.address,
            h.port,
            &h.user,
            login.pin,
            method,
            options,
            jump.as_ref().map(|a| &a.ssh),
        ),
    )
    .await
    .map_err(err)?
    .map_err(err)?;
    if state.profile(&db, &h.id)? != h {
        return Err("主机配置已变化".into());
    }
    if !db.check(&h, &k, login.accept)? {
        return Err("主机信任已撤销".into());
    }
    state.probes.lock().map_err(err)?.remove(&h.id);
    if !temporary {
        let _ = db.touch(&h.id);
    }
    let warning = save
        .and_then(|p| storage::remember(&h, &k.fingerprint, &p).err())
        .unwrap_or_default();
    state.sessions.lock().map_err(err)?.insert(
        h.id.clone(),
        Arc::new(Active {
            monitor: Default::default(),
            generation: uuid::Uuid::new_v4(),
            profile: Some(h),
            ssh,
            terms: Mutex::default(),
            cancel: Mutex::default(),
        }),
    );
    Ok(warning)
}
#[tauri::command]
fn session_alive(state: State<App>, id: String) -> bool {
    state.get(&id).is_ok_and(|a| !a.ssh.is_closed())
}
#[tauri::command]
async fn resolve_remote(state: State<'_, App>, id: String, path: String) -> R<(String, String)> {
    if !path.starts_with('/') || path.contains(char::is_control) {
        return Err("请输入绝对路径".into());
    }
    let a = state.get(&id)?;
    let s = a.ssh.sftp().await.map_err(err)?;
    let m = s.symlink_metadata(&path).await.map_err(err)?;
    if m.file_type().is_dir() {
        return Ok((path, String::new()));
    }
    let (parent, name) = path.rsplit_once('/').ok_or("路径无效")?;
    Ok((
        if parent.is_empty() { "/" } else { parent }.to_owned(),
        name.into(),
    ))
}
#[tauri::command]
fn stop_search(state: State<App>, id: String, token: String) -> R<()> {
    if let Some((t, stop)) = state.searches.lock().map_err(err)?.get(&id) {
        if t == &token {
            stop.store(true, Ordering::Relaxed)
        }
    }
    Ok(())
}
#[tauri::command]
async fn search_remote(
    state: State<'_, App>,
    id: String,
    token: String,
    query: ease_core::search::Query,
    page: tauri::ipc::Channel<Vec<ease_core::search::Found>>,
) -> R<ease_core::search::Summary> {
    let a = state.get(&id)?;
    let stop = Arc::new(AtomicBool::new(false));
    if let Some((_, old)) = state
        .searches
        .lock()
        .map_err(err)?
        .insert(id.clone(), (token.clone(), stop.clone()))
    {
        old.store(true, Ordering::Relaxed);
    }
    let result = async {
        let s = a.ssh.sftp().await.map_err(err)?;
        let result = ease_core::search::find(&s, &query, &stop, |items| page.send(items).is_ok())
            .await
            .map_err(err);
        let _ = s.close().await;
        result
    }
    .await;
    state
        .searches
        .lock()
        .map_err(err)?
        .retain(|key, (t, _)| key != &id || *t != token);
    result
}
#[tauri::command]
async fn browse(state: State<'_, App>, id: String, path: String) -> R<(String, Vec<Entry>)> {
    let a = state.get(&id)?;
    let s = a.ssh.sftp().await.map_err(err)?;
    let p = s.canonicalize(path).await.map_err(err)?;
    let entries = ease_core::list(&s, &p).await.map_err(err)?;
    let _ = s.close().await;
    Ok((p, entries))
}

#[tauri::command]
fn editor_dirty(state: State<App>, dirty: bool) {
    state.unsaved.store(dirty, Ordering::SeqCst);
}

#[tauri::command]
async fn read_document(
    state: State<'_, App>,
    id: String,
    path: String,
    hint: String,
) -> R<ease_core::editor::Document> {
    let a = state.get(&id)?;
    let s = a.ssh.sftp().await.map_err(err)?;
    let result = ease_core::editor::open(&s, &path, &hint).await.map_err(err);
    let _ = s.close().await;
    result
}

#[tauri::command]
async fn save_document(
    state: State<'_, App>,
    id: String,
    path: String,
    document: ease_core::editor::Document,
) -> R<String> {
    let a = state.get(&id)?;
    {
        let mut busy = a.cancel.lock().map_err(err)?;
        if busy.is_some() {
            return Err("已有任务".into());
        }
        *busy = Some(Arc::new(AtomicBool::new(false)));
    }
    let result = async {
        let s = a.ssh.sftp().await.map_err(err)?;
        let result = ease_core::editor::save(&s, &path, &document)
            .await
            .map_err(err);
        let _ = s.close().await;
        result
    }
    .await;
    *a.cancel.lock().map_err(err)? = None;
    result
}

#[tauri::command]
async fn change_files(
    state: State<'_, App>,
    id: String,
    change: ease_core::operations::Change,
) -> R<()> {
    let a = state.get(&id)?;
    let stop = Arc::new(AtomicBool::new(false));
    {
        let mut busy = a.cancel.lock().map_err(err)?;
        if busy.is_some() {
            return Err("已有任务".into());
        }
        *busy = Some(stop.clone());
    }
    let result = async {
        let s = a.ssh.sftp().await.map_err(err)?;
        let transfer = ease_core::Transfer {
            pause: None,
            cancel: &stop,
            progress: &|_, _| {},
        };
        let result = ease_core::operations::apply(&s, &change, &transfer)
            .await
            .map_err(err);
        let _ = s.close().await;
        result
    }
    .await;
    *a.cancel.lock().map_err(err)? = None;
    result
}
#[tauri::command]
async fn mkdir(state: State<'_, App>, id: String, dir: String, name: String) -> R<()> {
    let s = state.get(&id)?.ssh.sftp().await.map_err(err)?;
    s.create_dir(ease_core::child(&dir, &name).map_err(err)?)
        .await
        .map_err(err)
}
#[tauri::command]
fn cancel(state: State<App>, id: String) -> R<()> {
    if let Some(flag) = state.get(&id)?.cancel.lock().map_err(err)?.as_ref() {
        flag.store(true, Ordering::Relaxed)
    }
    Ok(())
}
#[tauri::command]
async fn local_forward(
    state: State<'_, App>,
    id: String,
    destination: Option<(String, u16, u16)>,
    stop: bool,
) -> R<Option<u16>> {
    configure_forward(&state, id, destination, stop)
}
fn configure_forward(
    state: &App,
    id: String,
    destination: Option<(String, u16, u16)>,
    stop: bool,
) -> R<Option<u16>> {
    let a = state.get(&id)?;
    let mut tunnels = state.tunnels.lock().map_err(err)?;
    tunnels.retain(|_, (_, task)| !task.is_finished());
    if stop {
        if let Some((_, task)) = tunnels.remove(&id) {
            task.abort()
        }
        return Ok(None);
    }
    if let Some((port, _)) = tunnels.get(&id) {
        return Ok(Some(*port));
    }
    let Some((host, port, local)) = destination else {
        return Ok(None);
    };
    if host.is_empty() || host.len() > 255 || port == 0 || a.ssh.is_closed() {
        return Err("请检查地址和端口".into());
    }
    let listener =
        std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, local)).map_err(err)?;
    listener.set_nonblocking(true).map_err(err)?;
    let bound = listener.local_addr().map_err(err)?.port();
    let listener = tokio::net::TcpListener::from_std(listener).map_err(err)?;
    let task = tokio::spawn(async move {
        let mut clients = tokio::task::JoinSet::new();
        while !a.ssh.is_closed() {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(1)) => {},
                _ = clients.join_next(), if !clients.is_empty() => {},
                incoming = listener.accept(), if clients.len() < 32 => {
                    let Ok((mut socket,_)) = incoming else {break};
                    let active = a.clone();
                    let target = host.clone();
                    clients.spawn(async move {
                        if let Ok(Ok(channel)) = timeout(Duration::from_secs(15),active.ssh.direct(&target,port)).await {
                            let _ = tokio::io::copy_bidirectional(&mut socket,&mut channel.into_stream()).await;
                        }
                    });
                }
            }
        }
    });
    tunnels.insert(id, (bound, task));
    Ok(Some(bound))
}
#[tauri::command]
async fn disconnect(state: State<'_, App>, id: String) -> R<()> {
    let a = state.get(&id)?;
    if a.cancel.lock().map_err(err)?.is_some() {
        return Err("请先完成传输".into());
    }
    state.sessions.lock().map_err(err)?.remove(&id);
    if let Some((_, task)) = state.tunnels.lock().map_err(err)?.remove(&id) {
        task.abort()
    }
    if let Some((_, stop)) = state.searches.lock().map_err(err)?.remove(&id) {
        stop.store(true, Ordering::Relaxed);
    }
    state.probes.lock().map_err(err)?.remove(&id);
    state.temporary.lock().map_err(err)?.remove(&id);
    a.terms.lock().map_err(err)?.clear();
    let _ = timeout(Duration::from_secs(3), a.ssh.disconnect()).await;
    Ok(())
}
#[tauri::command]
fn live_sessions(state: State<App>) -> R<Vec<(Host, String, bool, bool)>> {
    let sessions = state.sessions.lock().map_err(err)?;
    let mut result = Vec::new();
    for a in sessions.values() {
        if let Some(h) = &a.profile {
            let transferring = a.cancel.lock().map_err(err)?.is_some();
            result.push((
                h.clone(),
                a.generation.to_string(),
                !a.ssh.is_closed(),
                transferring,
            ));
        }
    }
    Ok(result)
}
#[tauri::command]
async fn upload_capacity(
    state: State<'_, App>,
    id: String,
    generation: String,
    path: String,
) -> R<Option<u64>> {
    let a = state.get(&id)?;
    if a.generation.to_string() != generation || !path.starts_with('/') || path.contains('\0') {
        return Ok(None);
    }
    let bytes = timeout(Duration::from_secs(3), async {
        let s = a.ssh.sftp().await.ok()?;
        let info = s.fs_info(path).await.ok()??;
        if info.fragment_size == 0 {
            return None;
        }
        info.blocks_avail.checked_mul(info.fragment_size)
    })
    .await
    .unwrap_or_default();
    if !Arc::ptr_eq(&a, &state.get(&id)?) {
        return Ok(None);
    }
    Ok(bytes)
}
#[tauri::command]
async fn monitor_sample(
    state: State<'_, App>,
    id: String,
    generation: String,
    group: String,
) -> R<String> {
    let a = state.get(&id)?;
    if a.generation.to_string() != generation || a.ssh.is_closed() {
        return Err("offline".into());
    }
    let _guard = a.monitor.try_lock().map_err(|_| "busy")?;
    let result = a
        .ssh
        .monitor(&group)
        .await
        .map_err(|e| match e.to_string().as_str() {
            "unsupported" => "unsupported",
            "timeout" => "timeout",
            _ => "unavailable",
        })?;
    if !Arc::ptr_eq(&a, &state.get(&id)?) {
        return Err("offline".into());
    }
    Ok(result)
}
#[tauri::command]
fn initial_host(state: State<App>) -> R<Option<String>> {
    Ok(state.initial_host.lock().map_err(err)?.take())
}
#[cfg(desktop)]
#[tauri::command]
fn new_workspace(db: State<Store>, id: Option<String>) -> R<()> {
    let mut cmd = std::process::Command::new(std::env::current_exe().map_err(err)?);
    cmd.env_remove("EASE_OPEN_PROFILE");
    if let Some(id) = id {
        db.get(&id)?;
        cmd.env("EASE_OPEN_PROFILE", id);
    }
    if std::env::args_os().any(|a| a == "--portable") {
        cmd.arg("--portable");
    }
    let mut child = cmd.spawn().map_err(err)?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context = tauri::generate_context!();
    // Windows uses the session strip as its title bar. Keep native frames elsewhere.
    #[cfg(windows)]
    let context = {
        let mut context = context;
        if let Some(main) = context
            .config_mut()
            .app
            .windows
            .iter_mut()
            .find(|w| w.label == "main")
        {
            main.decorations = false;
        }
        context
    };
    let builder = tauri::Builder::default();
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    #[cfg(target_os = "android")]
    let builder = builder.plugin(documents::init());
    builder
        .manage(App::default())
        .setup(|app| {
            let portable = std::env::args_os().any(|a| a == "--portable");
            let dir = if portable {
                std::env::current_exe()?
                    .parent()
                    .ok_or("Missing application folder")?
                    .join("EaseShellData")
            } else {
                app.path().app_data_dir()?
            };
            #[cfg(debug_assertions)]
            let dir = std::env::var_os("EASE_TEST_DATA")
                .map(std::path::PathBuf::from)
                .unwrap_or(dir);
            std::fs::create_dir_all(&dir)?;
            #[cfg(windows)]
            {
                let lock = std::fs::OpenOptions::new()
                    .create(true)
                    .truncate(false)
                    .read(true)
                    .write(true)
                    .open(dir.join("instances.lock"))?;
                lock.try_lock_shared()?;
                *app.state::<App>().instance_lock.lock().unwrap() = Some(lock);
            }
            #[cfg(target_os = "android")]
            app.state::<documents::Documents>().prepare()?;
            let file = dir.join("workspace.sqlite3");
            if !portable && dir == app.path().app_data_dir()? {
                storage::upgrade_brand(&file)?;
            }
            app.manage(Store::open(&file)?);
            #[cfg(desktop)]
            app.manage(folder_sync::ManagerState::new(dir.to_path_buf()));
            #[cfg(desktop)]
            ease_core::set_resume_directory(dir.join("transfer-parts"));
            #[cfg(desktop)]
            {
                *app.state::<App>().initial_host.lock().unwrap() =
                    std::env::var("EASE_OPEN_PROFILE").ok();
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            let app = window.state::<App>();
            if let tauri::WindowEvent::DragDrop(e) = event {
                files::drag(window, &app, e);
            }
            #[cfg(desktop)]
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if app.unsaved.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = tauri::Emitter::emit(window, "editor-close", ());
                    return;
                }
                let busy = app
                    .sessions
                    .lock()
                    .unwrap()
                    .values()
                    .any(|a| a.cancel.lock().unwrap().is_some());
                if busy {
                    api.prevent_close();
                    rfd::MessageDialog::new()
                        .set_title("EaseShell")
                        .set_description(if window.state::<Store>().english() {
                            "Wait for the transfer to finish or cancel it before closing."
                        } else {
                            "传输尚未结束，请等待完成或先取消传输。"
                        })
                        .show();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            #[cfg(desktop)]
            folder_sync::sync_pick,
            #[cfg(desktop)]
            folder_sync::sync_release,
            #[cfg(desktop)]
            folder_sync::sync_scan,
            #[cfg(desktop)]
            folder_sync::sync_apply,
            #[cfg(desktop)]
            folder_sync::sync_control,
            updates::release_info,
            updates::release_link,
            read_document,
            save_document,
            editor_dirty,
            workspace,
            save_host,
            library::saved_items,
            library::save_item,
            library::remove_item,
            temporary_host,
            discard_temporary,
            import::preview_ssh_config,
            import::import_profiles,
            #[cfg(desktop)]
            choose_key,
            #[cfg(target_os = "android")]
            documents::document_status,
            #[cfg(target_os = "android")]
            documents::choose_key,
            agent_keys,
            pin_host,
            edit_group,
            preference,
            save_layout,
            manage,
            probe,
            connect,
            session_alive,
            live_sessions,
            monitor_sample,
            upload_capacity,
            initial_host,
            #[cfg(desktop)]
            new_workspace,
            local_forward,
            terminal::terminal,
            terminal::close_terminal,
            terminal::input,
            terminal::ack,
            resolve_remote,
            search_remote,
            stop_search,
            browse,
            mkdir,
            change_files,
            files::choose,
            #[cfg(windows)]
            files::drop_target,
            exchange::exchange_capabilities,
            exchange::paste_formats,
            exchange::inspect_paste,
            exchange::copy_remote,
            exchange::copy_downloads,
            #[cfg(windows)]
            exchange::export_remote,
            files::bind_transfers,
            files::transfer,
            files::control_transfer,
            files::release,
            files::conflicts,
            files::reveal,
            cancel,
            disconnect
        ])
        .run(context)
        .expect("Tauri startup failed")
}
