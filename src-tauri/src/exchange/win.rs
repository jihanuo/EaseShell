use super::*;
use crate::desktop;
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND},
        System::{
            DataExchange::*,
            Memory::*,
            Ole::{CF_DIB, CF_DIBV5, CF_HDROP, CF_UNICODETEXT},
        },
    },
};
pub(super) fn available() -> bool {
    true
}
pub(super) fn stamp() -> u64 {
    unsafe { GetClipboardSequenceNumber() as u64 }
}
fn registered(name: &str) -> u32 {
    let name = name.encode_utf16().chain([0]).collect::<Vec<_>>();
    unsafe { RegisterClipboardFormatW(PCWSTR(name.as_ptr())) }
}
fn has(id: u32) -> bool {
    id != 0 && unsafe { IsClipboardFormatAvailable(id).is_ok() }
}
pub(super) fn formats() -> R<Formats> {
    let initial = stamp();
    let formats = Formats {
        remote: has(registered(REMOTE_FORMAT)),
        files: has(CF_HDROP.0.into())
            || has(registered("FileGroupDescriptorW"))
            || has(registered("FileGroupDescriptor"))
            || has(registered("Shell IDList Array")),
        image: has(registered("PNG")) || has(CF_DIB.0.into()) || has(CF_DIBV5.0.into()),
        text: has(CF_UNICODETEXT.0.into()),
        stamp: initial,
    };
    if stamp() != initial {
        return Err(CHANGED.into());
    }
    Ok(formats)
}
// Must run under the open clipboard guard. Never keep borrowed handles after close.
fn bytes(id: u32, limit: usize) -> R<Vec<u8>> {
    unsafe {
        let handle = HGLOBAL(GetClipboardData(id).map_err(|_| INVALID)?.0);
        let len = GlobalSize(handle);
        if len == 0 || len > limit {
            return Err("剪贴板内容过大或无效".into());
        }
        let ptr = GlobalLock(handle);
        if ptr.is_null() {
            return Err(INVALID.into());
        }
        let data = std::slice::from_raw_parts(ptr.cast::<u8>(), len).to_vec();
        let _ = GlobalUnlock(handle);
        Ok(data)
    }
}
pub(super) fn read(owner: isize, f: Formats) -> R<Native> {
    let _guard = desktop::open(HWND(owner as *mut _))?;
    if stamp() != f.stamp {
        return Err(CHANGED.into());
    }
    let mut data = Native::default();
    if f.remote {
        let raw = bytes(registered(REMOTE_FORMAT), 128)?;
        data.reference = String::from_utf8(raw.into_iter().take_while(|b| *b != 0).collect()).ok();
    } else if f.files {
        if !has(CF_HDROP.0.into()) {
            return Err(INVALID.into());
        }
        data.paths = desktop::pasted_locked()?;
        let effect = registered("Preferred DropEffect");
        data.cut = has(effect) && bytes(effect, 64)?.first().is_some_and(|b| b & 2 != 0);
    } else {
        if f.text {
            let raw = bytes(CF_UNICODETEXT.0.into(), 2 * MAX_TEXT + 16)?;
            let text = raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|a| u16::from_le_bytes([a[0], a[1]]))
                .take_while(|c| *c != 0)
                .collect::<Vec<_>>();
            if text.len() > MAX_TEXT {
                return Err("剪贴板文字过长".into());
            }
            data.text = Some(String::from_utf16_lossy(&text));
        }
        if f.image {
            let png = registered("PNG");
            if has(png) {
                data.png = Some(bytes(png, IMAGE_LIMIT)?);
            } else {
                let id = if has(CF_DIBV5.0.into()) {
                    CF_DIBV5
                } else {
                    CF_DIB
                };
                data.dib = Some(bytes(id.0.into(), super::picture::RAW_LIMIT + 1024)?);
            }
        }
    }
    Ok(data)
}
pub(super) fn write(owner: isize, data: Export, expected: Option<u64>) -> R<()> {
    let (format, bytes) = match data {
        Export::Files(p) => (
            CF_HDROP.0 as u32,
            desktop::clipboard_bytes(&p)
                .into_iter()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>(),
        ),
        Export::Remote(t) => (registered(REMOTE_FORMAT), t.bytes().chain([0]).collect()),
    };
    if format == 0 || bytes.is_empty() {
        return Err(INVALID.into());
    }
    let _guard = desktop::open(HWND(owner as *mut _))?;
    if expected.is_some_and(|before| before != stamp()) {
        return Err(CHANGED.into());
    }
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).map_err(err)?;
        let ptr = GlobalLock(mem);
        if !ptr.is_null() {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.cast(), bytes.len());
            let _ = GlobalUnlock(mem);
            if EmptyClipboard()
                .and_then(|_| SetClipboardData(format, Some(HANDLE(mem.0))))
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
pub(super) fn test_owner() -> isize {
    use windows::{core::w, Win32::UI::WindowsAndMessaging::*};
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            w!("Ease clipboard test"),
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None,
            None,
        )
        .unwrap()
        .0 as isize
    }
}
