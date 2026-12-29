//! Static OpenSSH profiles only. Never evaluate expressions or follow key paths.
use super::{err, storage::Store, R};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use tauri::State;
#[cfg(desktop)]
use tokio::io::AsyncReadExt;

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct Profile {
    name: String,
    address: String,
    user: String,
    port: u16,
    key: bool,
}
#[derive(Serialize, Default)]
pub struct Preview {
    hosts: Vec<Profile>,
    skipped: usize,
    ignored: usize,
}
fn plain(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 255
        && !s.starts_with('-')
        && !s
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || "*?!$%#[]/@\\\"'\x60".contains(c))
}
fn valid(h: &Profile) -> bool {
    plain(&h.name)
        && h.name.len() <= 120
        && plain(&h.address)
        && !h.address.trim_end_matches('.').is_empty()
        && (h.user.is_empty() || plain(&h.user))
        && h.port != 0
        && (!h.address.contains(':') || h.address.parse::<std::net::Ipv6Addr>().is_ok())
}
fn parse(text: &str) -> Preview {
    let mut p = Preview::default();
    let mut names = HashSet::new();
    let mut active = None::<Profile>;
    let mut seen = HashSet::new();
    let mut unsupported = false;
    for raw in text.trim_start_matches('\u{feff}').lines().chain(["Host"]) {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let (kind, value) = line.split_once([' ', '\t', '=']).unwrap_or((line, ""));
        let kind = kind.to_ascii_lowercase();
        let val = value.trim().trim_start_matches('=').trim();
        let v = val
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(val);
        if kind == "host" || kind == "match" {
            if let Some(h) = active.take() {
                if !unsupported && valid(&h) && names.insert(h.name.to_ascii_lowercase()) {
                    p.hosts.push(h)
                } else {
                    p.skipped += 1;
                }
            }
            seen.clear();
            unsupported = false;
            if kind == "match" {
                p.ignored += 1;
            } else if !v.is_empty() {
                active = Some(Profile {
                    name: v.into(),
                    address: v.into(),
                    port: 22,
                    ..Default::default()
                })
            }
            continue;
        }
        let Some(host) = active.as_mut() else {
            p.ignored += 1;
            continue;
        };
        if !seen.insert(kind.clone()) {
            p.ignored += 1;
            continue;
        }
        match kind.as_str() {
            "hostname" => host.address = v.into(),
            "user" => host.user = v.into(),
            "port" => host.port = v.parse().unwrap_or(0),
            "identityfile" => {
                host.key = true;
                p.ignored += 1;
            }
            "proxyjump" | "proxycommand" | "include" | "hostkeyalias" => unsupported = true,
            _ => p.ignored += 1,
        }
    }
    p
}
#[cfg(target_os = "android")]
#[tauri::command]
pub async fn preview_ssh_config(
    docs: State<'_, super::documents::Documents>,
) -> R<Option<Preview>> {
    Ok(docs.text().await?.map(|text| parse(&text)))
}
#[cfg(desktop)]
#[tauri::command]
pub async fn preview_ssh_config(db: State<'_, Store>) -> R<Option<Preview>> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_title(if db.english() {
            "Open SSH config"
        } else {
            "选择 SSH 配置文件"
        })
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let file = tokio::fs::File::open(file.path())
        .await
        .map_err(|_| "读取失败")?;
    let mut text = String::new();
    file.take(1048577)
        .read_to_string(&mut text)
        .await
        .map_err(|_| "请选择 UTF-8 格式的 SSH 配置文件")?;
    if text.len() > 1048576 || text.contains('\0') {
        return Err("请选择 UTF-8 格式的 SSH 配置文件".into());
    }
    Ok(Some(parse(&text)))
}
#[tauri::command]
pub fn import_profiles(db: State<Store>, profiles: Vec<Profile>, group: String) -> R<usize> {
    insert(&db, profiles, &group)
}
fn insert(db: &Store, profiles: Vec<Profile>, group: &str) -> R<usize> {
    if profiles.is_empty()
        || profiles.len() > 500
        || profiles.iter().any(|h| !valid(h) || h.user.is_empty())
    {
        return Err("请检查导入项和用户名".into());
    }
    let mut conn = db.0.lock().map_err(err)?;
    let tx = conn.transaction().map_err(err)?;
    let gid: Option<String> = if group.is_empty() {
        None
    } else {
        Some(
            tx.query_row("SELECT id FROM host_group WHERE name=?", [group], |r| {
                r.get(0)
            })
            .map_err(|_| "分组已变化")?,
        )
    };
    let mut count = 0;
    for h in profiles {
        count+=tx.execute("INSERT INTO host(id,label,address,port,username,group_id,auth_method) VALUES(?,?,?,?,?,?,?) ON CONFLICT(label COLLATE NOCASE) DO NOTHING",rusqlite::params![uuid::Uuid::new_v4().to_string(),h.name,h.address.trim_end_matches('.').to_ascii_lowercase(),h.port,h.user,gid,if h.key{"key"}else{"password"}]).map_err(err)?;
    }
    tx.commit().map_err(err)?;
    Ok(count)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    #[test]
    fn safe_preview_and_merge() -> R<()> {
        let p=parse("Host *\n  User wildcard\nHost api\n HostName API.example\n Port=2202\n User dev\n IdentityFile ~/.ssh/key\n Unknown skip\nHost proxy\n ProxyCommand none\nHost invalid\n Port 70000\nMatch all\n User demo\nHost local\n User test\nHost API\n User overwrite");
        assert_eq!((p.hosts.len(), p.skipped), (2, 4));
        assert!(p.ignored >= 4);
        let h = &p.hosts[0];
        assert!(h.key && h.port == 2202 && h.user == "dev");
        let db = Store::open(Path::new(":memory:")).map_err(err)?;
        assert_eq!(insert(&db, p.hosts.clone(), "")?, 2);
        let mut other = p.hosts;
        other[0].user = "changed".into();
        assert_eq!(insert(&db, other, "")?, 0);
        let all = db.snapshot()?.hosts;
        assert_eq!(all[0].user, "dev");
        assert!(all[0].key_path.is_none() && all[0].auth == "key");
        Ok(())
    }
}
