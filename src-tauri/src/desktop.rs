//! Windows folder targeting. Resolve the actual shell view, never its title or URL.
use super::{err, App, R};
use std::{
    ffi::OsString,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
};
use tauri::State;
use windows::{
    core::{w, Interface, PCWSTR},
    Win32::{
        Foundation::{GlobalFree, HANDLE, HWND, POINT},
        System::{Com::*, DataExchange::*, Memory::*, Ole::CF_HDROP, Variant::VARIANT},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
fn apartment() -> R<Apartment> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(err)?;
    }
    Ok(Apartment)
}
fn class(hwnd: HWND) -> String {
    let mut buf = [0; 128];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..n as usize])
}

fn desktop() -> R<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None).map_err(err)?;
        let path = OsString::from_wide(p.as_wide());
        CoTaskMemFree(Some(p.0.cast()));
        Ok(path.into())
    }
}

fn shell_views() -> R<Vec<(HWND, IShellView)>> {
    unsafe {
        let shell: IShellWindows =
            CoCreateInstance(&ShellWindows, None, CLSCTX_ALL).map_err(err)?;
        let mut views = Vec::new();
        for i in 0..shell.Count().map_err(err)? {
            let get = || -> windows::core::Result<_> {
                let service: IServiceProvider = shell.Item(&VARIANT::from(i))?.cast()?;
                let browser: IShellBrowser = service.QueryService(&SID_STopLevelBrowser)?;
                let view = browser.QueryActiveShellView()?;
                Ok((view.GetWindow()?, view))
            };
            if let Ok(pair) = get() {
                views.push(pair)
            }
        }
        Ok(views)
    }
}
fn folder(view: &IShellView) -> R<PathBuf> {
    unsafe {
        let fv: IFolderView = view.cast().map_err(err)?;
        let persist: IPersistFolder2 = fv.GetFolder().map_err(err)?;
        let pidl = persist.GetCurFolder().map_err(err)?;
        let mut buf = vec![0; 32768];
        let ok = SHGetPathFromIDListEx(pidl, &mut buf, GPFIDL_DEFAULT).as_bool();
        CoTaskMemFree(Some(pidl.cast()));
        if !ok {
            return Err("请拖到普通文件夹，虚拟位置不支持下载".into());
        }
        let len = buf.iter().position(|c| *c == 0).ok_or("目标路径过长")?;
        Ok(OsString::from_wide(&buf[..len]).into())
    }
}

fn resolve(hit: HWND) -> R<PathBuf> {
    unsafe {
        let root = GetAncestor(hit, GA_ROOT);
        if matches!(class(root).as_str(), "Progman" | "WorkerW") {
            if let Ok(view) =
                FindWindowExW(Some(root), None, w!("SHELLDLL_DefView"), PCWSTR::null())
            {
                if view == hit || IsChild(view, hit).as_bool() {
                    return desktop();
                }
            }
        }
        if class(root) == "CabinetWClass" {
            for (hwnd, view) in shell_views()? {
                if hwnd == hit || IsChild(hwnd, hit).as_bool() {
                    return folder(&view);
                }
            }
        }
    }
    Err("请拖到桌面或资源管理器文件列表的空白处，也可以点击下载".into())
}

pub async fn destination() -> R<PathBuf> {
    let mut pt = POINT::default();
    let hit = unsafe {
        GetCursorPos(&mut pt).map_err(err)?;
        WindowFromPoint(pt).0 as isize
    };
    // COM calls run in a dedicated STA so they can't stall WebView dispatch.
    let (tx, rx) = tokio::sync::oneshot::channel();
    std::thread::Builder::new()
        .spawn(move || {
            let _ = tx.send(resolve_directory(hit));
        })
        .map_err(err)?;
    rx.await.map_err(|_| "无法获取目标目录")?
}
fn resolve_directory(hit: isize) -> R<PathBuf> {
    let _apt = apartment()?;
    let hwnd = HWND(hit as *mut _);
    let path = resolve(hwnd)?;
    if !path.is_dir() {
        return Err("下载目录不可用".into());
    }
    Ok(path)
}

struct Clipboard;
impl Drop for Clipboard {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseClipboard();
        }
    }
}
fn open(owner: HWND) -> R<Clipboard> {
    unsafe {
        OpenClipboard(Some(owner)).map_err(|_| "剪贴板正忙，请稍后再试")?;
    }
    Ok(Clipboard)
}

pub fn pasted(owner: HWND) -> R<Vec<PathBuf>> {
    let _clipboard = open(owner)?;
    unsafe {
        let drop = HDROP(
            GetClipboardData(CF_HDROP.0 as u32)
                .map_err(|_| "请先在资源管理器复制文件")?
                .0,
        );
        let count = DragQueryFileW(drop, u32::MAX, None);
        if !(1..=4096).contains(&count) {
            return Err("请选择 1 至 4096 项".into());
        }
        (0..count)
            .map(|i| {
                let len = DragQueryFileW(drop, i, None);
                if len == 0 || len > 32767 {
                    return Err("文件路径无效".into());
                }
                let mut buf = vec![0; len as usize + 1];
                if DragQueryFileW(drop, i, Some(&mut buf)) != len {
                    return Err("无法读取文件路径".into());
                }
                Ok(PathBuf::from(OsString::from_wide(&buf[..len as usize])))
            })
            .collect()
    }
}

fn clipboard_bytes(paths: &[PathBuf]) -> Vec<u16> {
    let header = std::mem::size_of::<DROPFILES>();
    let mut buf = vec![0u16; header / 2];
    buf[0] = header as u16;
    buf[8] = 1; // DROPFILES.fWide
    for p in paths {
        buf.extend(p.as_os_str().encode_wide());
        buf.push(0);
    }
    buf.push(0);
    buf
}

#[tauri::command]
pub fn copy_downloads(window: tauri::Window, state: State<App>, tokens: Vec<String>) -> R<()> {
    if tokens.is_empty() {
        return Err("没有可复制的下载".into());
    }
    let paths = {
        let table = state.downloads.lock().map_err(err)?;
        tokens
            .iter()
            .map(|t| table.get(t).cloned().ok_or("下载记录已释放"))
            .collect::<Result<Vec<_>, _>>()?
    };
    if paths.iter().any(|p| !p.exists()) {
        return Err("下载文件已移动或删除".into());
    }
    let data = clipboard_bytes(&paths);
    let _clipboard = open(window.hwnd().map_err(err)?)?;
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, data.len() * 2).map_err(err)?;
        let ptr = GlobalLock(mem);
        if !ptr.is_null() {
            std::ptr::copy_nonoverlapping(data.as_ptr(), ptr.cast(), data.len());
            let _ = GlobalUnlock(mem);
            if EmptyClipboard()
                .and_then(|_| SetClipboardData(CF_HDROP.0 as u32, Some(HANDLE(mem.0))))
                .is_ok()
            {
                return Ok(());
            }
        }
        let _ = GlobalFree(Some(mem));
    }
    Err("复制文件失败".into())
}
#[cfg(test)]
pub(crate) fn test_destinations(explorer: isize) -> R<[PathBuf; 2]> {
    let _apt = apartment()?;
    let (hit, _) = shell_views()?
        .into_iter()
        .find(|(hwnd, _)| unsafe { GetAncestor(*hwnd, GA_ROOT).0 as isize == explorer })
        .ok_or("No matching shell view")?;
    let target = resolve(hit)?;
    for class in [w!("Progman"), w!("WorkerW")] {
        let mut previous = None;
        while let Ok(root) = unsafe { FindWindowExW(None, previous, class, PCWSTR::null()) } {
            previous = Some(root);
            if let Ok(view) =
                unsafe { FindWindowExW(Some(root), None, w!("SHELLDLL_DefView"), PCWSTR::null()) }
            {
                let desktop_view = resolve(view)?;
                assert_eq!(desktop_view, desktop()?);
                return Ok([target, desktop_view]);
            }
        }
    }
    Err("No matching desktop".into())
}
#[test]
fn clipboard_format_roundtrip() {
    let names = [
        PathBuf::from(r"C:\样本 a.txt"),
        PathBuf::from(r"C:\test.bin"),
    ];
    let data = clipboard_bytes(&names);
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, data.len() * 2).unwrap();
        let ptr = GlobalLock(mem);
        assert!(!ptr.is_null());
        std::ptr::copy_nonoverlapping(data.as_ptr(), ptr.cast(), data.len());
        let _ = GlobalUnlock(mem);
        for (i, path) in names.iter().enumerate() {
            let mut buf = [0u16; 256];
            let len = DragQueryFileW(HDROP(mem.0), i as u32, Some(&mut buf));
            assert_eq!(path.as_os_str(), OsString::from_wide(&buf[..len as usize]));
        }
        DragFinish(HDROP(mem.0));
    }
}
