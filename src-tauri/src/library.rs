//! Opt-in local favorites. Store references and layout only. A temporary host
//! or a stale address is never silently mapped to another account.
use crate::{err, Store, R};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    id: String,
    address: String,
    user: String,
    port: u16,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SavedTab {
    host: Profile,
    files: bool,
    title: Option<String>,
    pinned: bool,
    path: Option<String>,
    right: Option<String>,
    side: Option<u8>,
    pair: Option<usize>,
    twin: Option<usize>,
    right_term: Option<bool>,
}
#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum Record {
    Place {
        host: Profile,
        path: String,
        right: Option<String>,
    },
    Workspace {
        tabs: Vec<SavedTab>,
        ratio: u8,
        active: usize,
    },
    Snippet {
        body: String,
    },
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    id: String,
    name: String,
    data: Record,
}
fn text(s: &str) -> bool {
    !s.trim().is_empty() && s.chars().count() <= 100 && !s.contains(char::is_control)
}
fn path(s: &str) -> bool {
    s.starts_with('/') && s.len() <= 8192 && !s.contains(char::is_control)
}
impl Profile {
    fn matches(&self, db: &Store) -> bool {
        !self.id.starts_with("temp:")
            && db.get(&self.id).is_ok_and(|h| {
                h.user == self.user && h.address == self.address && h.port == self.port
            })
    }
}
impl Item {
    fn valid(&self, db: &Store) -> bool {
        if !text(&self.name) {
            return false;
        }
        match &self.data {
            Record::Place {
                host,
                path: p,
                right,
            } => host.matches(db) && path(p) && right.as_deref().is_none_or(path),
            Record::Workspace {
                tabs,
                ratio,
                active,
            } => {
                (32..=68).contains(ratio)
                    && (1..=64).contains(&tabs.len())
                    && *active < tabs.len()
                    && tabs.iter().enumerate().all(|(i, t)| {
                        t.host.matches(db)
                            && t.title.as_deref().is_none_or(text)
                            && t.side.is_none_or(|s| s <= 1)
                            && t.path.as_deref().is_none_or(path)
                            && t.right.as_deref().is_none_or(path)
                            && [t.pair, t.twin]
                                .into_iter()
                                .flatten()
                                .all(|j| i != j && j < tabs.len())
                    })
            }
            Record::Snippet { body } => {
                !body.trim().is_empty()
                    && body.len() <= 16384
                    && !body
                        .chars()
                        .any(|c| c.is_control() && !matches!(c, '\t' | '\n' | '\r'))
            }
        }
    }
}
fn read(db: &Store) -> R<Vec<Item>> {
    let conn = db.0.lock().map_err(err)?;
    let mut stmt = conn
        .prepare("SELECT data FROM workspace_item ORDER BY rowid DESC")
        .map_err(err)?;
    let items = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(err)?;
    items
        .map(|item| serde_json::from_str(&item.map_err(err)?).map_err(err))
        .collect()
}
fn save(db: &Store, mut item: Item) -> R<String> {
    if !item.valid(db) {
        return Err("请检查名称、主机和保存内容".into());
    }
    let new = item.id.is_empty();
    if new {
        item.id = Uuid::new_v4().to_string()
    }
    let data = serde_json::to_string(&item).map_err(err)?;
    if data.len() > 262144 {
        return Err("保存内容过大".into());
    }
    let count =
        db.0.lock()
            .map_err(err)?
            .execute(
                if new {
                    "INSERT INTO workspace_item(id,data) VALUES(?1,?2)"
                } else {
                    "UPDATE workspace_item SET data=?2 WHERE id=?1"
                },
                [&item.id, &data],
            )
            .map_err(err)?;
    if count != 1 {
        return Err("保存项已移除".into());
    }
    Ok(item.id)
}
#[tauri::command]
pub fn saved_items(db: State<Store>) -> R<Vec<Item>> {
    read(&db)
}
#[tauri::command]
pub fn save_item(db: State<Store>, item: Item) -> R<String> {
    save(&db, item)
}
#[tauri::command]
pub fn remove_item(db: State<Store>, id: String) -> R<()> {
    db.0.lock()
        .map_err(err)?
        .execute("DELETE FROM workspace_item WHERE id=?", [id])
        .map_err(err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opt_in_only_and_identity_scoped() -> R<()> {
        let temp = tempfile::tempdir().map_err(err)?;
        let path = temp.path().join("app.sqlite3");
        let db = Store::open(&path).map_err(err)?;
        db.0.lock().unwrap().execute_batch("INSERT INTO host(id,label,address,username,auth_method) VALUES('saved','demo','example.test','dev','password');").map_err(err)?;
        let place = |account: &str| Item {
            id: String::new(),
            name: "Files".into(),
            data: Record::Place {
                host: Profile {
                    id: "saved".into(),
                    address: "example.test".into(),
                    port: 22,
                    user: account.into(),
                },
                path: "/build".into(),
                right: Some("/release".into()),
            },
        };
        assert!(save(&db, place("other")).is_err());
        save(&db, place("dev"))?;
        assert!(serde_json::from_str::<Item>(r#"{"id":"","name":"demo","data":{"kind":"workspace","tabs":[],"active":0,"ratio":50,"password":"example"}}"#).is_err());
        drop(db);
        let db = Store::open(&path).map_err(err)?;
        let saved = read(&db)?;
        assert_eq!(saved.len(), 1);
        assert!(saved[0].valid(&db));
        db.0.lock()
            .unwrap()
            .execute("UPDATE host SET username='other'", [])
            .map_err(err)?;
        assert!(!saved[0].valid(&db));
        Ok(())
    }
}
