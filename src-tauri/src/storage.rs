mod behavior;
use super::{err, R};
pub use behavior::Behavior;
use ease_core::Identity;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::Mutex};
use uuid::Uuid;
type Sql<T> = rusqlite::Result<T>;

pub struct Store(pub Mutex<Connection>);
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Host {
    pub id: String,
    pub name: String,
    pub address: String,
    pub port: u16,
    pub user: String,
    pub group: String,
    pub auth: String,
    pub key_path: Option<String>,
    pub agent_id: Option<String>,
    pub agent_label: Option<String>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub last_used: i64,
    pub revision: i64,
    pub production: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reading {
    language: String,
    ui_size: u8,
    terminal_size: u8,
}
#[derive(Serialize, Deserialize)]
pub struct Layout {
    ratio: u8,
    folded: bool,
    parallel: u8,
}
#[derive(Serialize)]
pub struct Snapshot {
    pub hosts: Vec<Host>,
    groups: Vec<String>,
    theme: String,
    #[serde(rename = "terminalTheme")]
    terminal_theme: String,
    compact: bool,
    reading: Reading,
    behavior: Behavior,
    layout: Layout,
    vault: bool,
}
const HOSTS:&str="SELECT h.id,label,address,port,username,coalesce(g.name,''),auth_method,revision,production,desktop_key_path,agent_id,agent_label,pinned,last_used FROM host h LEFT JOIN host_group g ON h.group_id=g.id";
fn decode(r: &rusqlite::Row) -> Sql<Host> {
    Ok(Host {
        id: r.get(0)?,
        name: r.get(1)?,
        address: r.get(2)?,
        port: r.get(3)?,
        user: r.get(4)?,
        group: r.get(5)?,
        auth: r.get(6)?,
        key_path: r.get(9)?,
        agent_id: r.get(10)?,
        agent_label: r.get(11)?,
        pinned: r.get(12)?,
        last_used: r.get(13)?,
        revision: r.get(7)?,
        production: r.get(8)?,
    })
}
/// Copy the previous development profile once. Do not change the old file
/// or import any credential from the previous app's vault.
pub fn upgrade_brand(path: &Path) -> Sql<()> {
    if path.exists() {
        return Ok(());
    }
    let Some(base) = path.parent().and_then(Path::parent) else {
        return Ok(());
    };
    let previous = base.join("dev.kumoshell.client").join("workspace.sqlite3");
    if !previous.is_file() {
        return Ok(());
    }
    let old = Connection::open_with_flags(previous, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let tmp = path.with_extension(format!("{}.sqlite3", Uuid::new_v4()));
    old.execute(
        "VACUUM INTO ?1",
        [tmp.to_str()
            .ok_or_else(|| rusqlite::Error::InvalidPath(tmp.clone()))?],
    )?;
    let result = std::fs::hard_link(&tmp, path);
    let _ = std::fs::remove_file(&tmp);
    if result.is_err() && !path.is_file() {
        return Err(rusqlite::Error::InvalidPath(path.to_path_buf()));
    }
    Ok(())
}
impl Store {
    pub fn open(path: &Path) -> Sql<Self> {
        let db = Connection::open(path)?;
        db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA busy_timeout=3000;")?;
        let version = db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?;
        match version {
            0 => db.execute_batch(include_str!("../../docs/design/schema.sql"))?,
            1..=6 => {
                // Keep a consistent, non-overwriting copy for the previous desktop build.
                let backup = path.with_extension(format!("v{version}.{}.sqlite3", Uuid::new_v4()));
                db.execute(
                    "VACUUM INTO ?1",
                    [backup
                        .to_str()
                        .ok_or_else(|| rusqlite::Error::InvalidPath(backup.clone()))?],
                )?;
                if version < 3 {
                    db.execute_batch("BEGIN IMMEDIATE;")?;
                    if version == 1 {
                        db.execute_batch("ALTER TABLE preferences ADD COLUMN terminal_theme TEXT NOT NULL DEFAULT 'auto';
                        UPDATE preferences SET theme='dark' WHERE theme='system';")?;
                    }
                    db.execute_batch(
                    "ALTER TABLE preferences ADD COLUMN language TEXT NOT NULL DEFAULT 'zh-CN' CHECK(language IN ('zh-CN','en'));
                     ALTER TABLE preferences ADD COLUMN ui_size INTEGER NOT NULL DEFAULT 15 CHECK(ui_size BETWEEN 14 AND 18);
                     ALTER TABLE preferences ADD COLUMN terminal_size INTEGER NOT NULL DEFAULT 16 CHECK(terminal_size BETWEEN 12 AND 28);
                     PRAGMA user_version=3;
                     COMMIT;",
                )?;
                }
            }
            7 => (),
            _ => return Err(rusqlite::Error::InvalidQuery),
        }
        if version < 4 {
            db.execute_batch(include_str!("../../docs/design/upgrade-v4.sql"))?;
        }
        if version < 5 {
            db.execute_batch(include_str!("../../docs/design/upgrade-v5.sql"))?;
        }
        if version < 6 {
            db.execute_batch(include_str!("../../docs/design/upgrade-v6.sql"))?;
        }
        if version < 7 {
            db.execute_batch(include_str!("../../docs/design/upgrade-v7.sql"))?;
        }
        Ok(Self(Mutex::new(db)))
    }
    pub fn get(&self, id: &str) -> R<Host> {
        self.0
            .lock()
            .map_err(err)?
            .query_row(&format!("{HOSTS} WHERE h.id=?"), [id], decode)
            .map_err(err)
    }
    pub fn snapshot(&self) -> R<Snapshot> {
        let db = self.0.lock().map_err(err)?;
        let snapshot = || -> Sql<Snapshot> {
            let hosts = db
                .prepare(&format!("{HOSTS} ORDER BY pinned DESC,h.rowid"))?
                .query_map([], decode)?
                .collect::<Sql<_>>()?;
            let groups = db
                .prepare("SELECT name FROM host_group ORDER BY rowid")?
                .query_map([], |r| r.get(0))?
                .collect::<Sql<_>>()?;
            let (theme, compact, terminal_theme, reading, behavior) = db.query_row(
                "SELECT theme,density='compact',terminal_theme,language,ui_size,terminal_size,behavior FROM preferences WHERE id=1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, Reading {language:r.get(3)?,ui_size:r.get(4)?,terminal_size:r.get(5)?}, Behavior::decode(&r.get::<_,String>(6)?))),
            )?;
            Ok(Snapshot {
                layout: db.query_row(
                    "SELECT ratio,folded,parallel FROM workspace_layout WHERE id=1",
                    [],
                    |r| {
                        Ok(Layout {
                            ratio: r.get(0)?,
                            folded: r.get(1)?,
                            parallel: r.get(2)?,
                        })
                    },
                )?,
                hosts,
                groups,
                theme,
                terminal_theme,
                compact,
                reading,
                behavior,
                vault: cfg!(windows),
            })
        };
        snapshot().map_err(err)
    }
    pub fn connection_options(&self) -> R<ease_core::ConnectionOptions> {
        let raw: String = self
            .0
            .lock()
            .map_err(err)?
            .query_row("SELECT behavior FROM preferences WHERE id=1", [], |r| {
                r.get(0)
            })
            .map_err(err)?;
        Ok(Behavior::decode(&raw).connection_options())
    }
    pub fn layout(&self, v: &Layout) -> R<()> {
        if !(32..=68).contains(&v.ratio) || !(1..=3).contains(&v.parallel) {
            return Err("无效的显示设置".into());
        }
        self.0
            .lock()
            .map_err(err)?
            .execute(
                "UPDATE workspace_layout SET ratio=?,folded=?,parallel=? WHERE id=1",
                params![v.ratio, v.folded, v.parallel],
            )
            .map_err(err)?;
        Ok(())
    }
    #[cfg(any(desktop, test))]
    pub fn english(&self) -> bool {
        self.0
            .lock()
            .ok()
            .and_then(|db| {
                db.query_row(
                    "SELECT language='en' FROM preferences WHERE id=1",
                    [],
                    |r| r.get(0),
                )
                .ok()
            })
            .unwrap_or(false)
    }
    pub fn preference(
        &self,
        theme: &str,
        compact: bool,
        terminal_theme: &str,
        reading: &Reading,
        behavior: &Behavior,
    ) -> R<()> {
        let settings = behavior.encode()?;
        if !matches!(theme, "dark" | "light" | "system")
            || !matches!(reading.language.as_str(), "zh-CN" | "en")
            || !(14..=18).contains(&reading.ui_size)
            || !(12..=28).contains(&reading.terminal_size)
        {
            return Err("无效的显示设置".into());
        }
        if terminal_theme.is_empty()
            || terminal_theme.len() > 48
            || !terminal_theme
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b == b'-')
        {
            return Err("无效的终端主题".into());
        }
        self.0
            .lock()
            .map_err(err)?
            .execute(
                "UPDATE preferences SET theme=?,density=?,terminal_theme=?,language=?,ui_size=?,terminal_size=?,behavior=? WHERE id=1",
                params![
                    theme,
                    if compact { "compact" } else { "normal" },
                    terminal_theme,reading.language,reading.ui_size,reading.terminal_size,settings
                ],
            )
            .map_err(err)?;
        Ok(())
    }
    pub fn pin(&self, id: &str, pinned: bool) -> R<()> {
        let n = self
            .0
            .lock()
            .map_err(err)?
            .execute("UPDATE host SET pinned=? WHERE id=?", params![pinned, id])
            .map_err(err)?;
        if n == 1 {
            Ok(())
        } else {
            Err("配置已失效".into())
        }
    }
    pub fn touch(&self, id: &str) -> R<()> {
        self.0
            .lock()
            .map_err(err)?
            .execute(
                "UPDATE host SET last_used=CAST(unixepoch('subsec')*1000 AS INTEGER) WHERE id=?",
                [id],
            )
            .map_err(err)?;
        Ok(())
    }
    pub(crate) fn normalize(mut h: Host) -> R<Host> {
        h.name = h.name.trim().into();
        h.user = h.user.trim().into();
        h.address = h.address.trim().trim_end_matches('.').to_ascii_lowercase();
        if let Ok(ip) = h.address.parse::<std::net::IpAddr>() {
            h.address = ip.to_string()
        }
        if !matches!(h.auth.as_str(), "password" | "key" | "agent") {
            return Err("认证方式无效".into());
        }
        if h.auth != "key" {
            h.key_path = None;
        }
        if h.auth != "agent" {
            h.agent_id = None;
            h.agent_label = None;
        } else if h
            .agent_id
            .as_ref()
            .is_none_or(|s| s.is_empty() || s.len() > 128)
        {
            return Err("请选择 SSH Agent 密钥".into());
        }
        if [&h.name, &h.address, &h.user]
            .iter()
            .any(|s| s.chars().any(char::is_control))
            || h.name.chars().count() > 120
            || h.address.len() > 255
            || h.user.len() > 255
            || h.name.is_empty()
            || h.user.is_empty()
            || h.address.is_empty()
            || h.address.contains(['/', '@', '\\'])
            || h.address.contains(char::is_whitespace)
            || h.port == 0
        {
            return Err("请检查主机名、用户名、地址和端口".into());
        }
        Ok(h)
    }
    pub fn save(&self, h: Host) -> R<String> {
        let mut h = Self::normalize(h)?;
        let old = if h.id.is_empty() {
            h.id = Uuid::new_v4().to_string();
            None
        } else {
            Some(self.get(&h.id)?)
        };
        let db = self.0.lock().map_err(err)?;
        let group: Option<String> = if h.group.is_empty() {
            None
        } else {
            Some(
                db.query_row("SELECT id FROM host_group WHERE name=?", [&h.group], |r| {
                    r.get(0)
                })
                .map_err(|_| "分组已变化")?,
            )
        };
        if db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM host WHERE label=? COLLATE NOCASE AND id<>?)",
                params![h.name, h.id],
                |r| r.get::<_, bool>(0),
            )
            .map_err(err)?
        {
            return Err("主机别名已存在".into());
        }
        if let Some(prev) = old {
            if prev.revision != h.revision {
                return Err("主机信息已更新，请刷新".into());
            }
            if prev.address != h.address
                || prev.port != h.port
                || prev.user != h.user
                || prev.auth != h.auth
                || prev.key_path != h.key_path
                || prev.agent_id != h.agent_id
            {
                forget(&h.id)?
            }
            let n=db.execute("UPDATE host SET label=?,address=?,port=?,username=?,group_id=?,auth_method=?,desktop_key_path=?,agent_id=?,agent_label=?,production=?,revision=revision+1 WHERE id=? AND revision=?",params![h.name,h.address,h.port,h.user,group,h.auth,h.key_path,h.agent_id,h.agent_label,h.production,h.id,h.revision]).map_err(err)?;
            if n != 1 {
                return Err("配置已失效".into());
            }
        } else {
            db.execute("INSERT INTO host(id,label,address,port,username,group_id,auth_method,desktop_key_path,agent_id,agent_label,production,pinned) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)",params![h.id,h.name,h.address,h.port,h.user,group,h.auth,h.key_path,h.agent_id,h.agent_label,h.production,h.pinned]).map_err(err)?;
        }
        Ok(h.id)
    }
    pub fn group(&self, old: &str, new: &str) -> R<()> {
        let new = new.trim();
        if new == "未分组" || new.is_empty() && old.is_empty() {
            return Err("请输入其它分组名".into());
        }
        let db = self.0.lock().map_err(err)?;
        let count = if old.is_empty() {
            db.execute(
                "INSERT INTO host_group(id,name) VALUES(?,?)",
                params![Uuid::new_v4().to_string(), new],
            )
        } else if new.is_empty() {
            db.execute("DELETE FROM host_group WHERE name=?", [old])
        } else {
            db.execute(
                "UPDATE host_group SET name=? WHERE name=?",
                params![new, old],
            )
        }
        .map_err(|_| "分组名已存在或无法写入")?;
        if count != 1 {
            return Err("找不到原分组".into());
        }
        Ok(())
    }
    pub fn check(&self, h: &Host, k: &Identity, accept: bool) -> R<bool> {
        let db = self.0.lock().map_err(err)?;
        let saved: Option<Vec<u8>> = db
            .query_row(
                "SELECT public_key FROM host_trust WHERE address=? AND port=?",
                params![h.address, h.port],
                |r| r.get(0),
            )
            .optional()
            .map_err(err)?;
        if let Some(old) = saved {
            if old != k.blob {
                return Err("主机身份已变化，已停止连接。请联系管理员确认。".into());
            }
            return Ok(true);
        }
        if accept {
            db.execute(
                "INSERT INTO host_trust VALUES(?,?,?,?,unixepoch()*1000)",
                params![h.address, h.port, k.algorithm, k.blob],
            )
            .map_err(err)?;
        }
        Ok(accept)
    }
    pub fn reset(&self, h: &Host) -> R<()> {
        for other in self
            .snapshot()?
            .hosts
            .into_iter()
            .filter(|v| v.address == h.address && v.port == h.port)
        {
            forget(&other.id)?
        }
        self.0
            .lock()
            .map_err(err)?
            .execute(
                "DELETE FROM host_trust WHERE address=? AND port=?",
                params![h.address, h.port],
            )
            .map_err(err)?;
        Ok(())
    }
}
#[cfg(windows)]
fn vault(id: &str) -> R<keyring::Entry> {
    keyring::Entry::new("dev.easeshell.client", id).map_err(|_| "Windows 凭据管理器不可用".into())
}
#[cfg(windows)]
pub fn forget(id: &str) -> R<()> {
    match vault(id)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err("无法删除系统凭据".into()),
    }
}
#[cfg(not(windows))]
pub fn forget(_: &str) -> R<()> {
    Ok(())
}
#[cfg(windows)]
fn binding(h: &Host, pin: &str) -> String {
    format!(
        "v1|{}|{}|{}|{}|{}|{}|{}|",
        h.address.len(),
        h.address,
        h.port,
        h.user.len(),
        h.user,
        h.auth == "key",
        pin
    )
}
#[cfg(windows)]
pub fn read(h: &Host, pin: &str) -> R<String> {
    let stored = vault(&h.id)?
        .get_password()
        .map_err(|_| "没有可用凭据，请手动输入".to_string())?;
    stored
        .strip_prefix(&binding(h, pin))
        .map(str::to_owned)
        .ok_or("凭据与当前主机身份不符，请重新输入".into())
}
#[cfg(not(windows))]
pub fn read(_: &Host, _: &str) -> R<String> {
    Err("当前平台仅支持本次输入".into())
}
#[cfg(windows)]
pub fn remember(h: &Host, pin: &str, password: &str) -> R<()> {
    vault(&h.id)?
        .set_password(&(binding(h, pin) + password))
        .map_err(|_| "凭据未保存，请检查 Windows 凭据管理器".into())
}
#[cfg(not(windows))]
pub fn remember(_: &Host, _: &str, _: &str) -> R<()> {
    Err("不支持保存".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    #[test]
    #[ignore = "writes a disposable test entry to Windows Credential Manager"]
    fn windows_vault() -> R<()> {
        let h = Host {
            id: Uuid::new_v4().to_string(),
            name: "fixture".into(),
            address: "localhost".into(),
            port: 22,
            user: "demo".into(),
            auth: "password".into(),
            key_path: None,
            agent_id: None,
            agent_label: None,
            pinned: false,
            last_used: 0,
            group: String::new(),
            production: false,
            revision: 1,
        };
        let sample = Uuid::new_v4().to_string();
        remember(&h, "pin", &sample)?;
        let ok = read(&h, "pin").is_ok_and(|s| s == sample) && read(&h, "changed").is_err();
        forget(&h.id)?;
        assert!(ok && read(&h, "pin").is_err());
        Ok(())
    }
    #[test]
    fn upgrade_appearance() -> R<()> {
        for version in [1, 2] {
            upgrade_from(version)?;
        }
        Ok(())
    }
    fn upgrade_from(version: i64) -> R<()> {
        let dir = std::env::temp_dir().join(format!("ease-pref-{}", Uuid::new_v4()));
        std::fs::create_dir(&dir).map_err(err)?;
        let path = dir.join("workspace.sqlite3");
        let db = Store::open(&path).map_err(err)?;
        assert_eq!(db.snapshot()?.theme, "dark");
        assert_eq!(db.snapshot()?.terminal_theme, "auto");
        db.group("", "旧分组")?;
        db.0.lock()
            .map_err(err)?
            .execute_batch(
                &format!("DROP TABLE workspace_item; DROP TABLE workspace_layout; ALTER TABLE preferences DROP COLUMN behavior; ALTER TABLE preferences DROP COLUMN language;
                     ALTER TABLE preferences DROP COLUMN ui_size;
                     ALTER TABLE preferences DROP COLUMN terminal_size;
                     {}
                     UPDATE preferences SET theme='light',density='compact'; PRAGMA user_version={version};",
                     if version==1 { "ALTER TABLE preferences DROP COLUMN terminal_theme;" } else { "UPDATE preferences SET terminal_theme='nord';" }),
            )
            .map_err(err)?;
        drop(db);
        let db = Store::open(&path).map_err(err)?;
        let prefs = db.snapshot()?;
        assert!(
            prefs.theme == "light"
                && prefs.compact
                && prefs.terminal_theme == if version == 1 { "auto" } else { "nord" }
        );
        assert_eq!(prefs.groups, ["旧分组"]);
        assert_eq!(
            (
                prefs.reading.language.as_str(),
                prefs.reading.ui_size,
                prefs.reading.terminal_size
            ),
            ("zh-CN", 15, 16)
        );
        let mut reading = Reading {
            language: "en".into(),
            ui_size: 17,
            terminal_size: 22,
        };
        let custom = Behavior::decode(
            r#"{"cursor":"underline","wrap":true,"editorSize":17,"connectTimeout":60,"keepAlive":30}"#,
        );
        db.preference("dark", false, "tokyo-night", &reading, &custom)?;
        reading.ui_size = 19;
        assert!(db
            .preference("dark", false, "auto", &reading, &Behavior::default())
            .is_err());
        drop(db);
        let db = Store::open(&path).map_err(err)?;
        let prefs = db.snapshot()?;
        assert_eq!(prefs.behavior, custom);
        assert_eq!(db.connection_options()?.timeout.as_secs(), 60);
        assert_eq!(db.connection_options()?.keepalive.unwrap().as_secs(), 30);
        assert!(db.english() && prefs.reading.ui_size == 17 && prefs.reading.terminal_size == 22);
        assert!(prefs.theme == "dark" && !prefs.compact && prefs.terminal_theme == "tokyo-night");
        drop(db);
        let backups: Vec<_> = std::fs::read_dir(&dir)
            .map_err(err)?
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with(&format!("workspace.v{version}."))
            })
            .collect();
        assert_eq!(backups.len(), 1);
        let old = Connection::open(backups[0].path()).map_err(err)?;
        assert_eq!(
            old.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .map_err(err)?,
            version
        );
        drop(old);
        std::fs::remove_file(backups[0].path()).map_err(err)?;
        std::fs::remove_file(path).map_err(err)?;
        std::fs::remove_dir(dir).map_err(err)
    }
    #[test]
    fn migrate_profiles() -> R<()> {
        let p = std::env::temp_dir().join(format!("{}.sqlite", Uuid::new_v4()));
        let old = Connection::open(&p).map_err(err)?;
        old.execute_batch(include_str!("../../docs/design/schema.sql"))
            .map_err(err)?;
        old.execute_batch("INSERT INTO host(id,label,address,username,auth_method) VALUES('legacy','old','example.org','demo','key')").map_err(err)?;
        drop(old);
        let db = Store::open(&p).map_err(err)?;
        let mut host = db.get("legacy")?;
        assert_eq!(host.auth, "key");
        assert!(host.key_path.is_none());
        db.pin("legacy", true)?;
        db.touch("legacy")?;
        host.key_path = Some("local.key".into());
        db.save(host)?;
        let h = db.get("legacy")?;
        assert!(h.pinned && h.last_used > 0);
        assert_eq!(h.key_path.as_deref(), Some("local.key"));
        drop(db);
        let prefix = format!("{}.v3.", p.file_stem().unwrap().to_string_lossy());
        for f in std::fs::read_dir(std::env::temp_dir())
            .map_err(err)?
            .flatten()
        {
            if f.file_name().to_string_lossy().starts_with(&prefix) {
                std::fs::remove_file(f.path()).map_err(err)?;
            }
        }
        std::fs::remove_file(p).map_err(err)
    }
    #[test]
    fn brand_copy_is_independent_and_layout_survives_restart() -> R<()> {
        for version in [4, 5] {
            verify_brand_copy(version)?;
        }
        Ok(())
    }
    fn verify_brand_copy(version: i64) -> R<()> {
        let base = std::env::temp_dir().join(format!("ease-{}", Uuid::new_v4()));
        let old_dir = base.join("dev.kumoshell.client");
        let new_dir = base.join("dev.easeshell.client");
        std::fs::create_dir_all(&old_dir).map_err(err)?;
        std::fs::create_dir_all(&new_dir).map_err(err)?;
        let old = old_dir.join("workspace.sqlite3");
        let new = new_dir.join("workspace.sqlite3");
        let db = Connection::open(&old).map_err(err)?;
        db.execute_batch(include_str!("../../docs/design/schema.sql"))
            .map_err(err)?;
        db.execute_batch(include_str!("../../docs/design/upgrade-v4.sql"))
            .map_err(err)?;
        if version == 5 {
            db.execute_batch(include_str!("../../docs/design/upgrade-v5.sql"))
                .map_err(err)?;
        }
        db.execute_batch("INSERT INTO host_group(id,name) VALUES('g','staging');
            INSERT INTO host(id,group_id,label,address,username,auth_method,agent_id,pinned,last_used)
            VALUES('demo','g','build','build.example','demo','agent','sample-key',1,777);").map_err(err)?;
        drop(db);
        let before = std::fs::read(&old).map_err(err)?;
        upgrade_brand(&new).map_err(err)?;
        let db = Store::open(&new).map_err(err)?;
        assert_eq!(db.snapshot()?.groups, ["staging"]);
        let layout = db.snapshot()?.layout;
        assert_eq!(
            (layout.ratio, layout.folded, layout.parallel),
            (50, false, 2)
        );
        let host = db.get("demo")?;
        assert_eq!(host.agent_id.as_deref(), Some("sample-key"));
        assert!(host.pinned && host.last_used == 777);
        db.group("staging", "dev")?;
        db.layout(&Layout {
            ratio: 56,
            folded: true,
            parallel: 3,
        })?;
        assert!(db
            .layout(&Layout {
                ratio: 0,
                folded: false,
                parallel: 4
            })
            .is_err());
        drop(db);
        upgrade_brand(&new).map_err(err)?;
        let snapshot = Store::open(&new).map_err(err)?.snapshot()?;
        assert_eq!(snapshot.groups, ["dev"]);
        assert_eq!(snapshot.hosts[0].group, "dev");
        assert_eq!(
            (
                snapshot.layout.ratio,
                snapshot.layout.folded,
                snapshot.layout.parallel
            ),
            (56, true, 3)
        );
        assert_eq!(std::fs::read(&old).map_err(err)?, before);
        let backups: Vec<_> = std::fs::read_dir(&new_dir)
            .map_err(err)?
            .flatten()
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(&format!("workspace.v{version}."))
            })
            .collect();
        assert_eq!(backups.len(), 1);
        for entry in backups {
            let backup = Connection::open(entry.path()).map_err(err)?;
            assert_eq!(
                backup
                    .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                    .map_err(err)?,
                version
            );
            drop(backup);
            std::fs::remove_file(entry.path()).map_err(err)?;
        }
        for file in [new, old] {
            std::fs::remove_file(file).map_err(err)?;
        }
        for dir in [new_dir, old_dir, base] {
            std::fs::remove_dir(dir).map_err(err)?;
        }
        Ok(())
    }
    #[test]
    fn persist() -> R<()> {
        let p = std::env::temp_dir().join(format!("{}.sqlite", Uuid::new_v4()));
        let db = Store::open(&p).map_err(err)?;
        db.group("", "研发")?;
        let id = db.save(Host {
            id: String::new(),
            name: "测试".into(),
            address: "Example.org.".into(),
            user: "demo".into(),
            port: 22,
            group: "研发".into(),
            auth: "password".into(),
            key_path: None,
            agent_id: None,
            agent_label: None,
            pinned: false,
            last_used: 0,
            revision: 0,
            production: false,
        })?;
        let h = db.get(&id)?;
        assert_eq!(h.address, "example.org");
        db.save(h.clone())?;
        assert!(db.save(h.clone()).is_err());
        let mut k = Identity {
            algorithm: "test".into(),
            fingerprint: "test".into(),
            blob: vec![1],
        };
        assert!(!db.check(&h, &k, false)?);
        db.check(&h, &k, true)?;
        drop(db);
        let db = Store::open(&p).map_err(err)?;
        assert!(db.check(&h, &k, false)?);
        k.blob.push(2);
        assert!(db.check(&h, &k, true).is_err());
        db.group("研发", "新组")?;
        assert_eq!(db.get(&id)?.group, "新组");
        db.group("新组", "")?;
        assert_eq!(db.get(&id)?.group, "");
        drop(db);
        std::fs::remove_file(p).map_err(err)
    }
}
