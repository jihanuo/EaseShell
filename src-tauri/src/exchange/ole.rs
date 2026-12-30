//! Copy-only Windows Shell virtual files. The COM apartment owns the data
//! object and pumps messages independently of WebView2. We never publish
//! local placeholder paths or serve a remote directory as a file.
use super::*;
use std::{
    ffi::c_void,
    mem::{size_of, ManuallyDrop},
    sync::Mutex,
};
use windows::{
    core::{implement, Interface, Ref, Result as WinResult, BOOL, HRESULT},
    Win32::{
        Foundation::*,
        System::{
            Com::*,
            DataExchange::RegisterClipboardFormatW,
            Memory::*,
            Ole::*,
            SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS},
        },
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

struct Source {
    session: Weak<Active>,
    directory: String,
    entries: Vec<Entry>,
    created: Instant,
    runtime: tokio::runtime::Handle,
}
impl Source {
    fn valid(&self) -> bool {
        self.created.elapsed() < Duration::from_secs(900)
            && self.session.upgrade().is_some_and(|s| !s.ssh.is_closed())
    }
    fn new(session: &Arc<Active>, directory: String, entries: Vec<Entry>) -> R<Arc<Self>> {
        if !directory.starts_with('/')
            || directory.contains(char::is_control)
            || !(1..=256).contains(&entries.len())
        {
            return Err(INVALID.into());
        }
        let mut unique = std::collections::HashSet::new();
        for e in &entries {
            files::valid(&e.name)?;
            if !e.regular
                || e.dir
                || e.size.is_none()
                || e.name.encode_utf16().count() >= 260
                || !unique.insert(e.name.to_lowercase())
            {
                return Err("请选择普通文件，文件夹请使用下载到…".into());
            }
        }
        Ok(Arc::new(Self {
            session: Arc::downgrade(session),
            directory,
            entries,
            created: Instant::now(),
            runtime: tokio::runtime::Handle::current(),
        }))
    }
    // All bytes in this packed structure are initialized. Copy to a byte
    // vector rather than casting the alignment of a variable length array.
    fn descriptors(&self) -> Vec<u8> {
        let mut data = (self.entries.len() as u32).to_le_bytes().to_vec();
        for e in &self.entries {
            let size = e.size.unwrap_or(0);
            let mut file = FILEDESCRIPTORW {
                dwFlags: (FD_ATTRIBUTES.0 | FD_FILESIZE.0 | FD_PROGRESSUI.0 | FD_UNICODE.0) as u32,
                dwFileAttributes: 0x80,
                nFileSizeHigh: (size >> 32) as u32,
                nFileSizeLow: size as u32,
                ..Default::default()
            };
            if let Some(time) = e.modified {
                let ticks = (time as u64 + 11644473600) * 10_000_000;
                file.dwFlags |= FD_WRITESTIME.0 as u32;
                file.ftLastWriteTime = FILETIME {
                    dwLowDateTime: ticks as u32,
                    dwHighDateTime: (ticks >> 32) as u32,
                };
            }
            let mut name = [0u16; 260];
            for (unit, character) in name.iter_mut().zip(e.name.encode_utf16()) {
                *unit = character
            }
            file.cFileName = name;
            const _: () = assert!(size_of::<FILEDESCRIPTORW>() == 592);
            data.extend_from_slice(unsafe {
                std::slice::from_raw_parts(
                    (&file as *const FILEDESCRIPTORW).cast(),
                    size_of::<FILEDESCRIPTORW>(),
                )
            });
        }
        data
    }
}
struct Content {
    selection: Arc<Source>,
    index: usize,
    input: Mutex<Option<ease_core::remote_reader::Reader>>,
}
impl Content {
    fn size(&self) -> u64 {
        self.selection.entries[self.index].size.unwrap_or_default()
    }
    fn read(&self, offset: u64, buffer: &mut [u8]) -> WinResult<usize> {
        let source = &self.selection;
        if !source.valid() {
            return Err(STG_E_REVERTED.into());
        }
        let active = source.session.upgrade().ok_or(STG_E_REVERTED)?;
        let mut input = self.input.lock().map_err(|_| STG_E_READFAULT)?;
        // COM callbacks run only on our private STA; blocking never stalls the PTY.
        let result = source.runtime.block_on(async {
            if input.is_none() {
                let reader = ease_core::remote_reader::Reader::open(
                    &active.ssh,
                    &source.directory,
                    &source.entries[self.index],
                )
                .await?;
                *input = Some(reader);
            }
            input
                .as_mut()
                .expect("opened source")
                .read_at(offset, buffer)
                .await
        });
        if result.is_err() {
            if let Some(retired) = input.take() {
                source.runtime.spawn(retired.close());
            }
        }
        result.map_err(|_| STG_E_READFAULT.into())
    }
}
impl Drop for Content {
    fn drop(&mut self) {
        if let Ok(input) = self.input.get_mut() {
            if let Some(reader) = input.take() {
                self.selection.runtime.spawn(reader.close());
            }
        }
    }
}

#[implement(IStream)]
struct RemoteStream {
    file: Arc<Content>,
    offset: Mutex<u64>,
}
impl RemoteStream {
    fn stream(file: Arc<Content>, pos: u64) -> IStream {
        Self {
            file,
            offset: Mutex::new(pos),
        }
        .into()
    }
}
impl RemoteStream_Impl {
    fn read_into(&self, output: &mut [u8]) -> WinResult<usize> {
        let mut pos = self.offset.lock().map_err(|_| STG_E_READFAULT)?;
        let n = self.file.read(*pos, output)?;
        *pos += n as u64;
        Ok(n)
    }
}
impl ISequentialStream_Impl for RemoteStream_Impl {
    fn Read(&self, pv: *mut c_void, cb: u32, read: *mut u32) -> HRESULT {
        if !read.is_null() {
            unsafe { read.write(0) }
        }
        if cb == 0 {
            return S_OK;
        }
        if pv.is_null() || cb as usize > isize::MAX as usize {
            return STG_E_INVALIDPOINTER;
        }
        let mut total = 0;
        // Use initialized scratch space; the caller may provide uninitialized memory.
        let mut buf = vec![0; usize::min(cb as usize, 128 * 1024)];
        while total < cb {
            let amount = usize::min((cb - total) as usize, buf.len());
            match self.read_into(&mut buf[..amount]) {
                Ok(n) => {
                    unsafe {
                        std::ptr::copy_nonoverlapping(
                            buf.as_ptr(),
                            pv.cast::<u8>().add(total as usize),
                            n,
                        )
                    }
                    total += n as u32;
                    if !read.is_null() {
                        unsafe { read.write(total) }
                    }
                    if n < amount {
                        return S_FALSE;
                    }
                }
                Err(e) => return e.code(),
            }
        }
        S_OK
    }
    fn Write(&self, _: *const c_void, _: u32, written: *mut u32) -> HRESULT {
        if !written.is_null() {
            unsafe { written.write(0) }
        }
        STG_E_ACCESSDENIED
    }
}
impl IStream_Impl for RemoteStream_Impl {
    fn Seek(&self, delta: i64, origin: STREAM_SEEK, result: *mut u64) -> WinResult<()> {
        let mut position = self.offset.lock().map_err(|_| STG_E_SEEKERROR)?;
        let base = match origin {
            STREAM_SEEK_SET => 0,
            STREAM_SEEK_CUR => *position,
            STREAM_SEEK_END => self.file.size(),
            _ => return Err(STG_E_INVALIDFUNCTION.into()),
        };
        *position = base.checked_add_signed(delta).ok_or(STG_E_SEEKERROR)?;
        if !result.is_null() {
            unsafe { result.write(*position) }
        }
        Ok(())
    }
    fn SetSize(&self, _: u64) -> WinResult<()> {
        Err(STG_E_ACCESSDENIED.into())
    }
    fn CopyTo(
        &self,
        stm: Ref<IStream>,
        count: u64,
        read: *mut u64,
        written: *mut u64,
    ) -> WinResult<()> {
        let destination = stm.ok()?;
        let mut buf = vec![0u8; 128 * 1024];
        let mut sent = 0;
        if !read.is_null() {
            unsafe { read.write(0) }
        }
        if !written.is_null() {
            unsafe { written.write(0) }
        }
        while sent < count {
            let limit = (count - sent).min(buf.len() as u64) as usize;
            let n = self.read_into(&mut buf[..limit])?;
            if n == 0 {
                break;
            }
            if !read.is_null() {
                unsafe { read.write(sent + n as u64) }
            }
            let mut accepted = 0;
            unsafe {
                destination
                    .Write(buf.as_ptr().cast(), n as u32, Some(&mut accepted))
                    .ok()?
            };
            sent += accepted as u64;
            if !written.is_null() {
                unsafe { written.write(sent) }
            }
            if n != accepted as usize {
                return Err(STG_E_WRITEFAULT.into());
            }
        }
        Ok(())
    }
    fn Commit(&self, _: &STGC) -> WinResult<()> {
        Ok(())
    }
    fn Revert(&self) -> WinResult<()> {
        Err(STG_E_INVALIDFUNCTION.into())
    }
    fn LockRegion(&self, _: u64, _: u64, _: &LOCKTYPE) -> WinResult<()> {
        Err(STG_E_INVALIDFUNCTION.into())
    }
    fn UnlockRegion(&self, _: u64, _: u64, _: u32) -> WinResult<()> {
        Err(STG_E_INVALIDFUNCTION.into())
    }
    fn Stat(&self, stat: *mut STATSTG, _: &STATFLAG) -> WinResult<()> {
        if stat.is_null() {
            return Err(STG_E_INVALIDPOINTER.into());
        }
        unsafe {
            stat.write(STATSTG {
                r#type: STGTY_STREAM.0 as u32,
                cbSize: self.file.size(),
                grfMode: STGM_READ,
                ..Default::default()
            })
        }
        Ok(())
    }
    fn Clone(&self) -> WinResult<IStream> {
        Ok(RemoteStream::stream(
            self.file.clone(),
            *self.offset.lock().map_err(|_| STG_E_SEEKERROR)?,
        ))
    }
}

fn format(id: u16, index: i32, medium: TYMED) -> FORMATETC {
    FORMATETC {
        cfFormat: id,
        dwAspect: DVASPECT_CONTENT.0,
        lindex: index,
        tymed: medium.0 as u32,
        ..Default::default()
    }
}
fn memory(data: &[u8]) -> WinResult<STGMEDIUM> {
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, data.len())?;
        let ptr = GlobalLock(mem);
        if ptr.is_null() {
            let _ = GlobalFree(Some(mem));
            return Err(E_OUTOFMEMORY.into());
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), ptr.cast(), data.len());
        let _ = GlobalUnlock(mem);
        Ok(STGMEDIUM {
            tymed: TYMED_HGLOBAL.0 as u32,
            u: STGMEDIUM_0 { hGlobal: mem },
            ..Default::default()
        })
    }
}
#[implement(IDataObject)]
struct PromisedFiles {
    source: Arc<Source>,
    descriptor: u16,
    contents: u16,
    effect: u16,
    no_history: u16,
    no_cloud: u16,
}
impl PromisedFiles {
    fn create(source: Arc<Source>) -> WinResult<IDataObject> {
        let id = |s| {
            let code = unsafe { RegisterClipboardFormatW(s) };
            if code == 0 {
                return Err(E_FAIL);
            }
            Ok(code as u16)
        };
        Ok(Self {
            source,
            descriptor: id(CFSTR_FILEDESCRIPTORW)?,
            contents: id(CFSTR_FILECONTENTS)?,
            effect: id(CFSTR_PREFERREDDROPEFFECT)?,
            no_history: id(windows::core::w!("CanIncludeInClipboardHistory"))?,
            no_cloud: id(windows::core::w!("CanUploadToCloudClipboard"))?,
        }
        .into())
    }
}
impl PromisedFiles_Impl {
    fn matches(&self, p: *const FORMATETC) -> WinResult<FORMATETC> {
        if !self.source.valid() {
            return Err(STG_E_REVERTED.into());
        }
        let requested = unsafe { p.as_ref() }.ok_or(E_POINTER)?;
        if requested.dwAspect != DVASPECT_CONTENT.0 {
            return Err(DV_E_DVASPECT.into());
        }
        let medium = if requested.cfFormat == self.contents {
            if requested.lindex < -1 || requested.lindex >= self.source.entries.len() as i32 {
                return Err(DV_E_LINDEX.into());
            }
            TYMED_ISTREAM
        } else if [self.descriptor, self.effect, self.no_history, self.no_cloud]
            .contains(&requested.cfFormat)
        {
            TYMED_HGLOBAL
        } else {
            return Err(DV_E_FORMATETC.into());
        };
        if requested.tymed & medium.0 as u32 == 0 {
            return Err(DV_E_TYMED.into());
        }
        Ok(*requested)
    }
}
impl IDataObject_Impl for PromisedFiles_Impl {
    fn GetData(&self, request: *const FORMATETC) -> WinResult<STGMEDIUM> {
        let fmt = self.matches(request)?;
        if fmt.cfFormat == self.descriptor {
            return memory(&self.source.descriptors());
        }
        if fmt.cfFormat == self.effect {
            return memory(&DROPEFFECT_COPY.0.to_le_bytes());
        }
        if fmt.cfFormat == self.no_history || fmt.cfFormat == self.no_cloud {
            return memory(&0u32.to_le_bytes());
        }
        let index = usize::try_from(fmt.lindex).map_err(|_| DV_E_LINDEX)?;
        let file = Arc::new(Content {
            selection: self.source.clone(),
            index,
            input: Mutex::new(None),
        });
        let stream = RemoteStream::stream(file, 0);
        Ok(STGMEDIUM {
            tymed: TYMED_ISTREAM.0 as u32,
            u: STGMEDIUM_0 {
                pstm: ManuallyDrop::new(Some(stream)),
            },
            ..Default::default()
        })
    }
    fn GetDataHere(&self, _: *const FORMATETC, _: *mut STGMEDIUM) -> WinResult<()> {
        Err(DV_E_FORMATETC.into())
    }
    fn QueryGetData(&self, p: *const FORMATETC) -> HRESULT {
        self.matches(p).map_or_else(|e| e.code(), |_| S_OK)
    }
    fn GetCanonicalFormatEtc(&self, _: *const FORMATETC, out: *mut FORMATETC) -> HRESULT {
        if out.is_null() {
            return E_POINTER;
        }
        unsafe { out.write(FORMATETC::default()) }
        DATA_S_SAMEFORMATETC
    }
    fn SetData(&self, _: *const FORMATETC, _: *const STGMEDIUM, _: BOOL) -> WinResult<()> {
        Err(E_NOTIMPL.into())
    }
    fn EnumFormatEtc(&self, direction: u32) -> WinResult<IEnumFORMATETC> {
        if direction != DATADIR_GET.0 as u32 {
            return Err(E_NOTIMPL.into());
        }
        unsafe {
            SHCreateStdEnumFmtEtc(&[
                format(self.descriptor, -1, TYMED_HGLOBAL),
                format(self.contents, -1, TYMED_ISTREAM),
                format(self.effect, -1, TYMED_HGLOBAL),
                format(self.no_history, -1, TYMED_HGLOBAL),
                format(self.no_cloud, -1, TYMED_HGLOBAL),
            ])
        }
    }
    fn DAdvise(&self, _: *const FORMATETC, _: u32, _: Ref<IAdviseSink>) -> WinResult<u32> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }
    fn DUnadvise(&self, _: u32) -> WinResult<()> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }
    fn EnumDAdvise(&self) -> WinResult<IEnumSTATDATA> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }
}

#[implement(IDropSource)]
struct Drag;
impl IDropSource_Impl for Drag_Impl {
    fn QueryContinueDrag(&self, esc: BOOL, keys: MODIFIERKEYS_FLAGS) -> HRESULT {
        if esc.as_bool() {
            DRAGDROP_S_CANCEL
        } else if keys.0 & MK_LBUTTON.0 == 0 {
            DRAGDROP_S_DROP
        } else {
            S_OK
        }
    }
    fn GiveFeedback(&self, _: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}
// windows-rs maps both S_OK and S_FALSE to Ok(()) for this function. Ownership
// requires an exact S_OK; never clear a newer clipboard on expiry or disconnect.
#[link(name = "ole32")]
extern "system" {
    #[link_name = "OleIsCurrentClipboard"]
    fn is_current(value: *mut c_void) -> HRESULT;
}
struct Ole;
impl Ole {
    fn start() -> WinResult<Self> {
        unsafe { OleInitialize(None)? };
        Ok(Self)
    }
}
impl Drop for Ole {
    fn drop(&mut self) {
        unsafe { OleUninitialize() }
    }
}
fn offer(source: Arc<Source>, expected: u64, tx: tokio::sync::oneshot::Sender<R<()>>) {
    let prepare = || -> R<_> {
        let apartment = Ole::start().map_err(err)?;
        let files = PromisedFiles::create(source.clone()).map_err(err)?;
        if !source.valid() || platform::stamp() != expected {
            return Err(CHANGED.into());
        }
        let timer = unsafe { SetTimer(None, 0, 1000, None) };
        if timer == 0 {
            return Err("复制文件失败".into());
        }
        if unsafe { OleSetClipboard(&files) }.is_err() {
            unsafe {
                let _ = KillTimer(None, timer);
            }
            return Err("剪贴板正忙，请稍后再试".into());
        }
        Ok((apartment, files, timer))
    };
    let (_apartment, files, timer) = match prepare() {
        Ok(set) => set,
        Err(e) => {
            let _ = tx.send(Err(e));
            return;
        }
    };
    let _ = tx.send(Ok(()));
    unsafe {
        let mut msg = MSG::default();
        loop {
            if GetMessageW(&mut msg, None, 0, 0).0 <= 0 {
                break;
            }
            if msg.message == WM_TIMER && msg.wParam.0 == timer {
                if is_current(files.as_raw()) != S_OK {
                    break;
                }
                if !source.valid() {
                    let _ = OleSetClipboard(None::<&IDataObject>);
                    break;
                }
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = KillTimer(None, timer);
    }
}
pub(super) async fn export(
    active: &Arc<Active>,
    dir: String,
    items: Vec<Entry>,
    drag: bool,
) -> R<()> {
    let expected = platform::stamp();
    let source = Source::new(active, dir, items)?;
    let (tx, rx) = tokio::sync::oneshot::channel();
    std::thread::Builder::new()
        .name("ease-shell-format".into())
        .spawn(move || {
            if !drag {
                return offer(source, expected, tx);
            }
            let result = || -> R<()> {
                use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
                let _ole = Ole::start().map_err(err)?;
                let files = PromisedFiles::create(source).map_err(err)?;
                let mouse: IDropSource = Drag.into();
                let mut effect = DROPEFFECT_NONE;
                if unsafe { GetAsyncKeyState(VK_LBUTTON.0.into()) } >= 0 {
                    return Err("已取消".into());
                }
                let status = unsafe { DoDragDrop(&files, &mouse, DROPEFFECT_COPY, &mut effect) };
                if status == DRAGDROP_S_DROP && effect == DROPEFFECT_COPY {
                    return Ok(());
                }
                if status == DRAGDROP_S_CANCEL {
                    return Err("已取消".into());
                }
                Err("目标不接受文件，请使用下载到…".into())
            };
            let _ = tx.send(result());
        })
        .map_err(err)?;
    rx.await.map_err(err)?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env::var, fs, path::Path};
    use windows::core::HSTRING;
    const FIRST: &str = "临时 文件.txt";
    const EMPTY: &str = "empty.dat";
    fn check_stream(files: &IDataObject, data: &[u8]) -> WinResult<()> {
        unsafe {
            let c = RegisterClipboardFormatW(CFSTR_FILECONTENTS) as u16;
            assert_eq!(
                files.QueryGetData(&format(c, 2, TYMED_ISTREAM)),
                DV_E_LINDEX
            );
            let mut medium = files.GetData(&format(c, 0, TYMED_ISTREAM))?;
            let stream = medium.u.pstm.as_ref().unwrap();
            let mut position = 0;
            stream.Seek(-12, STREAM_SEEK_END, Some(&mut position))?;
            assert_eq!(position as usize, data.len() - 12);
            let mut bytes = [0u8; 32];
            let mut read = 0;
            assert_eq!(
                stream.Read(bytes.as_mut_ptr().cast(), 32, Some(&mut read)),
                S_FALSE
            );
            assert_eq!(read, 12);
            assert_eq!(&bytes[..12], &data[data.len() - 12..]);
            stream.Seek(3, STREAM_SEEK_SET, None)?;
            assert_eq!(
                stream.Read(bytes.as_mut_ptr().cast(), 32, Some(&mut read)),
                S_OK
            );
            assert_eq!(&bytes, &data[3..35]);
            ReleaseStgMedium(&mut medium);
        }
        Ok(())
    }
    fn copy_into(files: &IDataObject, destination: &Path) -> WinResult<()> {
        // The real Windows filesystem handler, in a new empty test folder.
        unsafe {
            let path = HSTRING::from(destination.as_os_str());
            let folder: IShellItem = SHCreateItemFromParsingName(&path, None)?;
            let target: IDropTarget = folder.BindToHandler(None, &BHID_SFUIObject)?;
            let mut effect = DROPEFFECT_COPY;
            let pt = POINTL::default();
            target.DragEnter(files, MK_LBUTTON, pt, &mut effect)?;
            assert_eq!(effect, DROPEFFECT_COPY);
            target.DragLeave()?;
            assert!(!destination.join(FIRST).exists());
            let mouse: IDropSource = Drag.into();
            assert_eq!(mouse.QueryContinueDrag(true, MK_LBUTTON), DRAGDROP_S_CANCEL);
            target.DragEnter(files, MK_LBUTTON, pt, &mut effect)?;
            target.DragOver(MK_LBUTTON, pt, &mut effect)?;
            target.Drop(files, MODIFIERKEYS_FLAGS(0), pt, &mut effect)?;
            assert_eq!(effect, DROPEFFECT_COPY);
        }
        Ok(())
    }
    #[test]
    #[ignore = "child of native_ole_roundtrip, disposable desktop only"]
    fn receive_promise_in_another_process() -> R<()> {
        if var("EASE_OLE_PASTE").as_deref() != Ok("1")
            || var("EASE_DISPOSABLE_DESKTOP").as_deref() != Ok("1")
        {
            return Ok(());
        }
        let dest = PathBuf::from(var("EASE_TMP").map_err(err)?).join("shell paste");
        let _ole = Ole::start().map_err(err)?;
        let obj = unsafe { OleGetClipboard() }.map_err(err)?;
        copy_into(&obj, &dest).map_err(err)?;
        unsafe { OleSetClipboard(None::<&IDataObject>) }.map_err(err)
    }
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore = "run via tests/loopback.py"]
    async fn native_ole_roundtrip() -> R<()> {
        let root = PathBuf::from(var("EASE_TMP").map_err(err)?);
        let child = root.join("remote").join("virtual");
        fs::create_dir(&child).map_err(err)?;
        let data: Vec<u8> = (0..(512 * 1024 + 123)).map(|i| (i % 251) as u8).collect();
        fs::write(child.join(FIRST), &data).map_err(err)?;
        fs::write(child.join(EMPTY), []).map_err(err)?;
        let ssh = ease_core::Session::login(
            "127.0.0.1",
            var("EASE_PORT").unwrap().parse().unwrap(),
            "demo",
            var("EASE_FP").unwrap(),
            var("EASE_PASSWORD").unwrap(),
            None,
        )
        .await
        .map_err(err)?;
        let sftp = ssh.sftp().await.map_err(err)?;
        let mut entries = ease_core::list(&sftp, "/virtual").await.map_err(err)?;
        entries.sort_by_key(|e| e.size == Some(0));
        assert_eq!(entries.len(), 2);
        let active = Arc::new(Active {
            monitor: Default::default(),
            generation: uuid::Uuid::new_v4(),
            profile: None,
            ssh,
            terms: Default::default(),
            cancel: Default::default(),
        });
        let source = Source::new(&active, "/virtual".into(), entries.clone())?;
        let check = |dir: PathBuf| -> R<()> {
            assert_eq!(fs::read(dir.join(FIRST)).map_err(err)?, data);
            assert_eq!(fs::read(dir.join(EMPTY)).map_err(err)?.len(), 0);
            Ok(())
        };
        let dest = root.join("shell drop");
        fs::create_dir(&dest).map_err(err)?;
        let path = dest.clone();
        let sample = data.clone();
        let selection = source.clone();
        std::thread::spawn(move || -> WinResult<()> {
            let _ole = Ole::start()?;
            let files = PromisedFiles::create(selection)?;
            check_stream(&files, &sample)?;
            copy_into(&files, &path)
        })
        .join()
        .unwrap()
        .map_err(err)?;
        check(dest)?;
        // Never use a developer's clipboard. A disposable Windows runner also
        // exercises marshaling across processes through the system clipboard.
        if var("EASE_DISPOSABLE_DESKTOP").as_deref() == Ok("1") {
            let dest = root.join("shell paste");
            fs::create_dir(&dest).map_err(err)?;
            export(&active, "/virtual".into(), entries, false).await?;
            let mut child = tokio::process::Command::new(std::env::current_exe().map_err(err)?);
            child
                .args([
                    "receive_promise_in_another_process",
                    "--ignored",
                    "--nocapture",
                ])
                .kill_on_drop(true)
                .env("EASE_OLE_PASTE", "1");
            let status = tokio::time::timeout(Duration::from_secs(60), child.status())
                .await
                .map_err(err)?
                .map_err(err)?;
            assert!(status.success());
            check(dest)?;
        }
        fs::write(child.join(FIRST), b"changed").map_err(err)?;
        let content = Content {
            selection: source.clone(),
            index: 0,
            input: Mutex::new(None),
        };
        let content = std::thread::spawn(move || {
            assert_eq!(
                content.read(0, &mut [0; 8]).unwrap_err().code(),
                STG_E_READFAULT
            );
            content
        })
        .join()
        .unwrap();
        drop(active);
        assert_eq!(
            content.read(0, &mut [0; 8]).unwrap_err().code(),
            STG_E_REVERTED
        );
        Ok(())
    }
}
