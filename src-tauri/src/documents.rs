//! Android's document picker owns URI permissions. Only operation-local
//! grants and display names reach the frontend. Never persist a document URI.
use super::{err, R};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};
use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    Manager, State, Wry,
};
use tempfile::TempDir;
pub struct Documents {
    handle: PluginHandle<Wry>,
    // A single Android activity owns the chooser. Different hosts may finish
    // downloading concurrently, but each must receive its own save result.
    picker: tokio::sync::Mutex<()>,
    cache: PathBuf,
    markers: PathBuf,
    interrupted: AtomicBool,
}
#[derive(Deserialize, Serialize)]
pub struct Status {
    shared: bool,
    #[serde(default)]
    interrupted: bool,
}
#[derive(Deserialize)]
struct Picked {
    name: Option<String>,
    text: Option<String>,
}
pub fn init() -> TauriPlugin<Wry> {
    Builder::new("documents")
        .setup(|app, api| {
            let handle = api.register_android_plugin("dev.easeshell.client", "DocumentsPlugin")?;
            app.manage(Documents {
                handle,
                picker: tokio::sync::Mutex::new(()),
                cache: app.path().app_cache_dir()?.join("easeshell-documents"),
                markers: app.path().app_data_dir()?.join("transfers"),
                interrupted: AtomicBool::new(false),
            });
            Ok(())
        })
        .build()
}
impl Documents {
    pub fn prepare(&self) -> std::io::Result<()> {
        use std::fs;
        fs::create_dir_all(&self.cache)?;
        fs::create_dir_all(&self.markers)?;
        // The directories are exclusively ours. Only remove stale items created
        // by stage() in a previous process. Provider files are never deleted.
        for item in fs::read_dir(&self.cache)? {
            let item = item?;
            if item.file_type()?.is_dir() && item.file_name().to_string_lossy().starts_with("item-")
            {
                fs::remove_dir_all(item.path())?;
            }
        }
        for item in fs::read_dir(&self.markers)? {
            let item = item?;
            if item.file_type()?.is_file()
                && uuid::Uuid::parse_str(&item.file_name().to_string_lossy()).is_ok()
            {
                self.interrupted.store(true, Ordering::Release);
                fs::remove_file(item.path())?;
            }
        }
        Ok(())
    }
    pub fn stage(&self) -> R<TempDir> {
        tempfile::Builder::new()
            .prefix("item-")
            .tempdir_in(&self.cache)
            .map_err(|_| "设备空间不足".into())
    }
    pub fn begin(&self) -> R<PathBuf> {
        let mark = self.markers.join(uuid::Uuid::new_v4().to_string());
        std::fs::File::create_new(&mark)
            .map_err(err)?
            .sync_all()
            .map_err(err)?;
        Ok(mark)
    }
    pub async fn text(&self) -> R<Option<String>> {
        let _picker = self.picker.lock().await;
        let response: Picked = self
            .handle
            .run_mobile_plugin_async("readText", json!({}))
            .await
            .map_err(|_| "请检查文件和读取权限")?;
        Ok(response.text)
    }
    pub async fn read(&self, folder: &TempDir, shared: bool) -> R<Option<String>> {
        let _picker = self.picker.lock().await;
        let response: Picked = self
            .handle
            .run_mobile_plugin_async(
                "selectFile",
                json!({"ticket":ticket(folder)?,"shared":shared}),
            )
            .await
            .map_err(|_| "请检查文件授权和设备空间")?;
        Ok(response.name)
    }
    pub async fn save(&self, folder: &TempDir, name: &str) -> R<String> {
        super::files::valid(name)?;
        let _picker = self.picker.lock().await;
        let response: Picked = self
            .handle
            .run_mobile_plugin_async("saveFile", json!({"ticket":ticket(folder)?,"name":name}))
            .await
            .map_err(|_| "保存未确认，请核对设备上的文件")?;
        response.name.ok_or("已取消".to_string())
    }
}
fn ticket(folder: &TempDir) -> R<&str> {
    folder
        .path()
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "授权已失效".into())
}
#[tauri::command]
pub async fn document_status(docs: State<'_, Documents>, dismiss: bool) -> R<Status> {
    let mut status: Status = docs
        .handle
        .run_mobile_plugin_async("status", json!({"dismiss":dismiss}))
        .await
        .map_err(|_| "请检查文件和读取权限")?;
    status.interrupted = docs.interrupted.swap(false, Ordering::AcqRel);
    Ok(status)
}
// Mobile hosts remember the authentication method, never a URI or local key path.
#[tauri::command]
pub async fn choose_key() -> R<Option<String>> {
    Err("手机端在连接时选择私钥".into())
}
