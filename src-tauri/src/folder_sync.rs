use super::*;
use ease_core::sync::{plan, Change, Root};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;
#[derive(Deserialize, Clone)]
pub struct Spec {
    id: String,
    path: String,
}
struct Plan {
    id: String,
    ends: [Spec; 2],
    gens: [Option<Uuid>; 2],
    paths: [String; 2],
    scope: String,
    items: Vec<Change>,
}
#[derive(Default)]
pub struct ManagerState {
    roots: Mutex<HashMap<String, PathBuf>>,
    plan: Mutex<Option<Arc<Plan>>>,
    busy: AtomicBool,
    pause: AtomicBool,
    stop: AtomicBool,
    status: Mutex<String>,
    pub dir: PathBuf,
}
struct Guard<'a>(&'a ManagerState);
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.0.busy.store(false, Ordering::SeqCst)
    }
}
impl ManagerState {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            ..Default::default()
        }
    }
    fn start(&self) -> R<Guard<'_>> {
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err("Busy".into());
        }
        self.pause.store(false, Ordering::Relaxed);
        self.stop.store(false, Ordering::Relaxed);
        *self.status.lock().unwrap() = String::new();
        Ok(Guard(self))
    }
    fn take_plan(&self, id: &str) -> R<Option<Arc<Plan>>> {
        let mut slot = self.plan.lock().map_err(err)?;
        Ok(slot.take_if(|p| p.id == id))
    }
    fn release(&self, plan: &str, roots: &[String]) -> R<()> {
        // A late dismissal must never discard a newer comparison.
        if !plan.is_empty() {
            self.take_plan(plan)?;
        }
        if !roots.is_empty() {
            let mut grants = self.roots.lock().map_err(err)?;
            for id in roots {
                grants.remove(id);
            }
        }
        Ok(())
    }
    fn db(&self) -> R<Connection> {
        let c = Connection::open(self.dir.join("sync.sqlite3")).map_err(err)?;
        c.busy_timeout(Duration::from_secs(3)).map_err(err)?;
        c.execute_batch("CREATE TABLE IF NOT EXISTS baseline(scope TEXT,path TEXT,stamp TEXT,PRIMARY KEY(scope,path));
 CREATE TABLE IF NOT EXISTS hashes(scope TEXT PRIMARY KEY,data BLOB);
 CREATE TABLE IF NOT EXISTS attempts(id TEXT PRIMARY KEY,scope TEXT,path TEXT,phase TEXT);").map_err(err)?;
        Ok(c)
    }
    async fn root(&self, state: &App, e: &Spec) -> R<(Root, Option<Uuid>)> {
        if e.id.is_empty() {
            let p = self
                .roots
                .lock()
                .map_err(err)?
                .get(&e.path)
                .cloned()
                .ok_or("Reselect local folder")?;
            files::inspect(&p)?;
            return Ok((Root::Local(p), None));
        }
        let a = state.get(&e.id)?;
        let s = a.ssh.sftp().await.map_err(err)?;
        Ok((
            Root::remote(s, e.path.clone()).await.map_err(err)?,
            Some(a.generation),
        ))
    }
}
#[tauri::command]
pub fn sync_release(m: State<ManagerState>, plan: String, roots: Vec<String>) -> R<()> {
    m.release(&plan, &roots)
}
#[tauri::command]
pub async fn sync_pick(m: State<'_, ManagerState>) -> R<Option<(String, String)>> {
    let Some(f) = rfd::AsyncFileDialog::new().pick_folder().await else {
        return Ok(None);
    };
    files::inspect(f.path())?;
    let p = f.path().canonicalize().map_err(err)?;
    let key = Uuid::new_v4().to_string();
    m.roots.lock().map_err(err)?.insert(key.clone(), p);
    Ok(Some((key, f.path().display().to_string())))
}
#[tauri::command]
pub fn sync_control(m: State<ManagerState>, action: String) -> R<String> {
    match action.as_str() {
        "pause" => m.pause.store(true, Ordering::Relaxed),
        "resume" => m.pause.store(false, Ordering::Relaxed),
        "cancel" => m.stop.store(true, Ordering::Relaxed),
        "status" => {}
        _ => return Err("Invalid action".into()),
    }
    Ok(m.status.lock().map_err(err)?.clone())
}
fn identity(state: &App, s: &Spec) -> R<String> {
    if s.id.is_empty() {
        return Ok(String::new());
    }
    let a = state.get(&s.id)?;
    Ok(a.profile
        .as_ref()
        .map(|h| {
            format!(
                "{}:{}:{}:{}:{}",
                h.id,
                h.user,
                h.address,
                h.port,
                a.ssh.peer_key()
            )
        })
        .unwrap_or_else(|| a.generation.to_string()))
}
#[derive(Serialize)]
pub struct Row {
    index: usize,
    path: String,
    action: String,
    size: String,
}
#[tauri::command]
pub async fn sync_scan(
    state: State<'_, App>,
    m: State<'_, ManagerState>,
    ends: [Spec; 2],
    exclude: Vec<String>,
    strict: bool,
) -> R<(String, Vec<Row>)> {
    let _guard = m.start()?;
    m.plan.lock().map_err(err)?.take();
    if ends[0].id.is_empty() && ends[1].id.is_empty() {
        return Err("Choose a remote".into());
    }
    let (a, ga) = m.root(&state, &ends[0]).await?;
    let (b, gb) = m.root(&state, &ends[1]).await?;
    let names = [identity(&state, &ends[0])?, identity(&state, &ends[1])?];
    if ga == gb
        || (ga.is_some()
            && gb.is_some()
            && state.get(&ends[0].id)?.ssh.peer_key() == state.get(&ends[1].id)?.ssh.peer_key())
    {
        let x = format!("{}/", a.path().trim_end_matches('/'));
        let y = format!("{}/", b.path().trim_end_matches('/'));
        if x.starts_with(&y) || y.starts_with(&x) {
            return Err("Overlapping roots".into());
        }
    }
    let scope =
        serde_json::to_string(&(names, a.path(), b.path(), exclude.clone())).map_err(err)?;
    let mut cache: [ease_core::sync::Cache; 2] = if strict {
        Default::default()
    } else {
        m.db()?
            .query_row("SELECT data FROM hashes WHERE scope=?", [&scope], |r| {
                r.get::<_, Vec<u8>>(0)
            })
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    };
    let scan = |side, n| {
        if n % 10 == 0 {
            *m.status.lock().unwrap() = format!("{side} · {n}")
        }
    };
    let sa = ga.map(|_| state.get(&ends[0].id)).transpose()?;
    let sb = gb.map(|_| state.get(&ends[1].id)).transpose()?;
    let left = a
        .scan_cached(
            sa.as_ref().map(|s| &s.ssh),
            &exclude,
            &m.stop,
            |n| scan("A", n),
            &mut cache[0],
        )
        .await
        .map_err(err)?;
    let right = b
        .scan_cached(
            sb.as_ref().map(|s| &s.ssh),
            &exclude,
            &m.stop,
            |n| scan("B", n),
            &mut cache[1],
        )
        .await
        .map_err(err)?;
    let mut seen = HashMap::new();
    for path in left.keys().chain(right.keys()) {
        for part in path.split('/') {
            files::valid(part)?;
        }
        if seen
            .insert(path.to_lowercase(), path)
            .is_some_and(|prev| prev != path)
        {
            return Err(format!("Name collision: {path}"));
        }
    }
    cache[0].retain(|path, _| left.contains_key(path));
    cache[1].retain(|path, _| right.contains_key(path));
    let mut db = m.db()?;
    let mut pending = std::collections::HashSet::<String>::new();
    {
        let mut q = db
            .prepare("SELECT path FROM attempts WHERE scope=?")
            .map_err(err)?;
        for item in q.query_map([&scope], |r| r.get(0)).map_err(err)? {
            pending.insert(item.map_err(err)?);
        }
    }
    if !strict && !pending.is_empty() {
        return Err("Incomplete sync. Run a full comparison.".into());
    }
    let tx = db.transaction().map_err(err)?;
    tx.execute(
        "INSERT OR REPLACE INTO hashes VALUES(?,?)",
        params![scope, serde_json::to_vec(&cache).map_err(err)?],
    )
    .map_err(err)?;
    if strict {
        let mut save = tx
            .prepare("INSERT OR REPLACE INTO baseline VALUES(?,?,?)")
            .map_err(err)?;
        for (path, stamp) in &left {
            if right.get(path) == Some(stamp) {
                if pending.contains(path) {
                    tx.execute(
                        "DELETE FROM attempts WHERE scope=? AND path=?",
                        params![scope, path],
                    )
                    .map_err(err)?;
                }
                save.execute(params![scope, path, format!("{:?}", Some(stamp))])
                    .map_err(err)?;
            }
        }
    }
    tx.commit().map_err(err)?;
    let mut items = plan(left, right);
    let mut query = db
        .prepare("SELECT stamp FROM baseline WHERE scope=?1 AND path=?2")
        .map_err(err)?;
    let mut rows = vec![];
    for (index, c) in items.iter_mut().enumerate() {
        let mut action = c.action.clone();
        if matches!(action.as_str(), "create" | "replace" | "mkdir") {
            use rusqlite::OptionalExtension;
            let prev: Option<String> = query
                .query_row(params![scope, c.path], |r| r.get(0))
                .optional()
                .map_err(err)?;
            if let Some(prev) = prev {
                if prev == format!("{:?}", c.target) {
                    action = "update".into()
                } else {
                    action = "conflict".into()
                }
            }
            if pending.contains(&c.path) {
                action = "conflict".into();
            }
        }
        rows.push(Row {
            index,
            path: c.path.clone(),
            action,
            size: c.size.clone(),
        })
    }
    let id = Uuid::new_v4().to_string();
    *m.plan.lock().map_err(err)? = Some(Arc::new(Plan {
        id: id.clone(),
        ends,
        gens: [ga, gb],
        paths: [a.path(), b.path()],
        scope,
        items,
    }));
    Ok((id, rows))
}
struct Locks(Vec<Arc<Active>>);
impl Drop for Locks {
    fn drop(&mut self) {
        for a in &self.0 {
            a.cancel.lock().unwrap().take();
        }
    }
}
#[tauri::command]
pub async fn sync_apply(
    state: State<'_, App>,
    m: State<'_, ManagerState>,
    id: String,
    selected: Vec<usize>,
) -> R<Vec<String>> {
    let _guard = m.start()?;
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(m.dir.join("sync.lock"))
        .map_err(err)?;
    lock.try_lock().map_err(err)?;
    let p = m.take_plan(&id)?.ok_or("Expired")?;
    let mut locks = Locks(vec![]);
    for (spec, g) in p.ends.iter().zip(p.gens) {
        if let Some(g) = g {
            let a = state.get(&spec.id)?;
            if g != a.generation {
                return Err("Reconnect and compare again".into());
            }
            if locks.0.iter().any(|x| Arc::ptr_eq(x, &a)) {
                continue;
            }
            let mut slot = a.cancel.lock().map_err(err)?;
            if slot.is_some() {
                return Err("Transfer in progress".into());
            }
            *slot = Some(Arc::new(AtomicBool::new(false)));
            drop(slot);
            locks.0.push(a);
        }
    }
    let (a, ga) = m.root(&state, &p.ends[0]).await?;
    let (b, gb) = m.root(&state, &p.ends[1]).await?;
    if [ga, gb] != p.gens || [a.path(), b.path()] != p.paths {
        return Err("Expired".into());
    }
    let mut selected: std::collections::BTreeSet<_> = selected.into_iter().collect();
    let parents: std::collections::HashSet<_> = selected
        .iter()
        .filter_map(|i| p.items.get(*i))
        .flat_map(|c| c.path.match_indices('/').map(|(i, _)| &c.path[..i]))
        .collect();
    for (i, c) in p.items.iter().enumerate() {
        if c.action == "mkdir" && parents.contains(c.path.as_str()) {
            selected.insert(i);
        }
    }
    let mut db = m.db()?;
    let mut errors = vec![];
    let total = selected.len();
    for (n, i) in selected.into_iter().enumerate() {
        let c = p.items.get(i).ok_or("Expired")?;
        if !matches!(c.action.as_str(), "mkdir" | "create" | "replace") {
            return Err("Invalid action".into());
        }
        while m.pause.load(Ordering::Relaxed) && !m.stop.load(Ordering::Relaxed) {
            tokio::time::sleep(Duration::from_millis(150)).await
        }
        if m.stop.load(Ordering::Relaxed) {
            errors.push("Cancelled".into());
            break;
        }
        let attempt = Uuid::new_v4();
        let key = attempt.to_string();
        db.execute(
            "INSERT INTO attempts VALUES(?,?,?,'pending')",
            params![key, p.scope, c.path],
        )
        .map_err(err)?;
        let progress = |done, size| {
            *m.status.lock().unwrap() =
                format!("{}/{} · {} · {done}/{size} B", n + 1, total, c.path)
        };
        progress(0, 0);
        let tr = ease_core::Transfer {
            pause: None,
            cancel: &m.stop,
            progress: &progress,
        };
        let result = b.apply(&a, c, &tr, attempt).await;
        let tx = db.transaction().map_err(err)?;
        if let Err(e) = result {
            errors.push(format!("{}: {e:#}", c.path));
            tx.execute(
                "UPDATE attempts SET phase='review' WHERE id=?",
                params![key],
            )
            .map_err(err)?;
        } else {
            tx.execute(
                "INSERT OR REPLACE INTO baseline VALUES(?,?,?)",
                params![p.scope, c.path, format!("{:?}", c.source)],
            )
            .map_err(err)?;
            tx.execute(
                "DELETE FROM attempts WHERE scope=? AND path=?",
                params![p.scope, c.path],
            )
            .map_err(err)?;
        }
        tx.commit().map_err(err)?;
        if !errors.is_empty() {
            break;
        }
    }
    Ok(errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_release_only_forgets_the_matching_preview_and_grants() {
        let state = ManagerState::default();
        *state.plan.lock().unwrap() = Some(Arc::new(Plan {
            id: "new".into(),
            ends: std::array::from_fn(|_| Spec {
                id: String::new(),
                path: String::new(),
            }),
            gens: [None; 2],
            paths: Default::default(),
            scope: String::new(),
            items: vec![],
        }));
        for id in ["used", "active"] {
            state
                .roots
                .lock()
                .unwrap()
                .insert(id.into(), PathBuf::from(id));
        }
        state.release("old", &["used".into()]).unwrap();
        assert!(state.take_plan("other").unwrap().is_none());
        assert!(state.plan.lock().unwrap().is_some());
        assert_eq!(state.roots.lock().unwrap().len(), 1);
        assert!(state.roots.lock().unwrap().contains_key("active"));
        state.release("new", &["active".into()]).unwrap();
        assert!(state.plan.lock().unwrap().is_none());
        assert!(state.roots.lock().unwrap().is_empty());
    }
}
