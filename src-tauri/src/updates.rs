use super::{App, R};

#[tauri::command]
pub fn release_link(page: String) -> R<()> {
    let target = match page.as_str() {
        "repo" => "",
        "notes" => "/releases",
        "issues" => "/issues/new/choose",
        "license" => "/blob/main/LICENSE",
        _ => return Err("link".into()),
    };
    let url = format!("https://github.com/jihanuo/EaseShell{target}");
    #[cfg(windows)]
    let run = std::process::Command::new("explorer.exe").arg(url).spawn();
    #[cfg(target_os = "linux")]
    let run = std::process::Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let run = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "android")]
    {
        let _ = url;
        Err("unsupported".into())
    }
    #[cfg(not(target_os = "android"))]
    run.map(|_| ()).map_err(super::err)
}

#[tauri::command]
pub async fn release_info(
    handle: tauri::AppHandle,
    state: tauri::State<'_, App>,
    action: String,
    expected: String,
) -> R<String> {
    #[cfg(not(windows))]
    {
        let _ = (handle, state, action, expected);
        Ok("other".into())
    }
    #[cfg(windows)]
    {
        use tauri_plugin_updater::UpdaterExt;
        let installed = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.join("EaseShell.install").is_file()))
            .unwrap_or(false)
            && !std::env::args_os().any(|a| a == "--portable");
        if action == "mode" {
            return Ok(if installed { "installed" } else { "zip" }.into());
        }
        let idle = || {
            !state.unsaved.load(std::sync::atomic::Ordering::SeqCst)
                && state.sessions.lock().is_ok_and(|s| s.is_empty())
                && state.controls.lock().is_ok_and(|s| s.is_empty())
        };
        if action == "install" && (!installed || !idle()) {
            return Err("busy".into());
        }
        let updater = handle
            .updater_builder()
            .timeout(std::time::Duration::from_secs(45))
            .build()
            .map_err(|_| "config")?;
        let Some(update) = updater.check().await.map_err(|_| "check")? else {
            return Ok(String::new());
        };
        let v = &update.version;
        if update.download_url.as_str()!=format!("https://github.com/jihanuo/EaseShell/releases/download/v{v}/EaseShell-v{v}-windows-x64-Setup.exe"){return Err("source".into())}
        if action == "check" {
            return Ok(v.clone());
        }
        if action != "install" || v != &expected {
            return Err("changed".into());
        }
        let bytes = update
            .download(|_, _| {}, || {})
            .await
            .map_err(|_| "download")?;
        if !idle() {
            return Err("busy".into());
        }
        let guard = state.instance_lock.lock().map_err(|_| "busy")?;
        let lock = guard.as_ref().ok_or("busy")?;
        lock.unlock().map_err(|_| "busy")?;
        if lock.try_lock().is_err() {
            lock.try_lock_shared().map_err(|_| "busy")?;
            return Err("busy".into());
        }
        let installed = update.install(bytes);
        let _ = lock.unlock();
        let _ = lock.try_lock_shared();
        installed.map_err(|_| "install")?;
        Ok(String::new())
    }
}
