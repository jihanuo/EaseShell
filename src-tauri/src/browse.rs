use super::{err, App, Entry, R};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tauri::State;
use tokio::sync::Notify;

// A host may have two panes, a folder chooser and an upload preflight at once.
// Each cancellable read owns its own SFTP channel and a unique request token.
type Key = (String, String);
#[derive(Default)]
pub(crate) struct Listings(Mutex<HashMap<Key, Arc<Notify>>>);

struct Pending<'a> {
    owner: &'a Listings,
    key: Key,
    stop: Arc<Notify>,
}

impl Listings {
    fn begin(&self, key: Key) -> R<Pending<'_>> {
        let mut active = self.0.lock().map_err(err)?;
        if active.contains_key(&key) {
            return Err("重复的目录请求".into());
        }
        let stop = Arc::new(Notify::new());
        active.insert(key.clone(), stop.clone());
        Ok(Pending {
            owner: self,
            key,
            stop,
        })
    }

    fn stop(&self, key: Key) -> R<()> {
        if let Some(stop) = self.0.lock().map_err(err)?.get(&key) {
            stop.notify_one();
        }
        Ok(())
    }
}

impl Drop for Pending<'_> {
    fn drop(&mut self) {
        if let Ok(mut active) = self.owner.0.lock() {
            active.remove(&self.key);
        }
    }
}

#[tauri::command]
pub(crate) fn stop_browse(state: State<App>, id: String, token: String) -> R<()> {
    state.listings.stop((id, token))
}

#[tauri::command]
pub(crate) async fn browse(
    state: State<'_, App>,
    id: String,
    path: String,
    token: Option<String>,
) -> R<(String, Vec<Entry>)> {
    let a = state.get(&id)?;
    let pending = token.map(|t| state.listings.begin((id, t))).transpose()?;
    let s = a.ssh.sftp().await.map_err(err)?;
    let read = async {
        let p = s.canonicalize(path).await.map_err(err)?;
        let entries = ease_core::list(&s, &p).await.map_err(err)?;
        Ok((p, entries))
    };
    let result = if let Some(pending) = pending {
        tokio::select! {
            biased;
            _ = pending.stop.notified() => Err("已停止读取目录".into()),
            result = read => result,
        }
    } else {
        read.await
    };
    let _ = s.close().await;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn stop_only_the_requested_listing_and_release_on_drop() {
        let listings = Listings::default();
        let key = ("host".into(), "left".into());
        let left = listings.begin(key.clone()).unwrap();
        let right = listings.begin(("host".into(), "right".into())).unwrap();
        let other = listings.begin(("other".into(), "left".into())).unwrap();
        assert!(listings.begin(key.clone()).is_err());
        listings.stop(key.clone()).unwrap();
        tokio::select! {
            biased;
            _ = right.stop.notified() => panic!("cancelled the other pane"),
            _ = other.stop.notified() => panic!("cancelled the other host"),
            _ = left.stop.notified() => (),
            _ = std::future::ready(()) => panic!("missed the cancellation"),
        }
        drop((left, right, other));
        listings.stop(key).unwrap();
        assert!(listings.0.lock().unwrap().is_empty());
    }
}
