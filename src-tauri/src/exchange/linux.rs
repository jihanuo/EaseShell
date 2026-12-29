use super::*;
use gtk::{
    gdk::{Atom, SELECTION_CLIPBOARD},
    Clipboard, TargetEntry, TargetFlags,
};
use std::cell::Cell;
const URIS: &str = "text/uri-list";
const GNOME: &str = "x-special/gnome-copied-files";
const KDE: &str = "application/x-kde-cutselection";
const PORTAL: &str = "application/vnd.portal.filetransfer";
const PNG: &str = "image/png";
thread_local! {
    static GENERATION:Cell<u64>=const{Cell::new(1)};
    static CONNECTED:Cell<bool>=const{Cell::new(false)};
}
pub(super) fn available() -> bool {
    gtk::is_initialized_main_thread()
}
fn clipboard() -> Clipboard {
    let cb = Clipboard::get(&SELECTION_CLIPBOARD);
    if !CONNECTED.replace(true) {
        cb.connect_owner_change(|_, _| GENERATION.set(GENERATION.get().wrapping_add(1)));
    }
    cb
}
pub(super) fn stamp() -> u64 {
    GENERATION.get()
}
fn targets(cb: &Clipboard) -> Vec<String> {
    cb.wait_for_targets()
        .unwrap_or_default()
        .into_iter()
        .map(|t| t.name().to_string())
        .collect()
}
pub(super) fn formats() -> R<Formats> {
    let cb = clipboard();
    let types = targets(&cb);
    let has = |s: &str| types.iter().any(|t| t == s);
    Ok(Formats {
        remote: has(REMOTE_FORMAT),
        files: has(URIS) || has(GNOME) || has(PORTAL),
        image: has(PNG),
        text: has("UTF8_STRING")
            || has("STRING")
            || types.iter().any(|t| t.starts_with("text/plain")),
        stamp: stamp(),
    })
}
fn read_bytes(cb: &Clipboard, ty: &str, max: usize) -> R<Vec<u8>> {
    let data = cb.wait_for_contents(&Atom::intern(ty)).ok_or(INVALID)?;
    if data.length() <= 0 || data.length() as usize > max {
        return Err(INVALID.into());
    }
    Ok(data.data())
}
pub(super) fn read(_: isize, f: Formats) -> R<Native> {
    let cb = clipboard();
    let mut data = Native::default();
    let get = |ty: &str| {
        String::from_utf8(read_bytes(&cb, ty, MAX_TEXT * 4)?).map_err(|_| INVALID.to_owned())
    };
    if f.remote {
        data.reference = Some(get(REMOTE_FORMAT)?);
    } else if f.files {
        let types = targets(&cb);
        let has = |s: &str| types.iter().any(|t| t == s);
        let sandbox =
            std::path::Path::new("/.flatpak-info").exists() || std::env::var_os("SNAP").is_some();
        if has(PORTAL) && (sandbox || (!has(URIS) && !has(GNOME))) {
            let raw = get(PORTAL)?;
            let key = raw.trim_end_matches('\0');
            if key.is_empty() || key.len() > 4096 || key.contains(char::is_control) {
                return Err(INVALID.into());
            }
            data.portal = Some(key.to_owned());
        } else {
            let raw = get(if has(GNOME) { GNOME } else { URIS })?;
            let mut lines = raw.trim_end_matches('\0').lines();
            if has(GNOME) {
                data.cut = match lines.next() {
                    Some("cut") => true,
                    Some("copy") => false,
                    _ => return Err(INVALID.into()),
                };
            }
            for uri in lines.filter(|v| !v.is_empty() && !v.starts_with('#')) {
                if data.paths.len() >= 4096 {
                    return Err(INVALID.into());
                }
                data.paths.push(file_url(uri)?);
            }
        }
        if has(KDE) {
            data.cut |= get(KDE)?.starts_with('1')
        }
    } else {
        if f.image {
            data.png = Some(read_bytes(&cb, PNG, IMAGE_LIMIT)?);
        }
        if f.text {
            data.text = Some(
                cb.wait_for_text()
                    .filter(|s| s.len() <= MAX_TEXT)
                    .ok_or(INVALID)?
                    .to_string(),
            )
        }
    }
    Ok(data)
}
pub(super) fn write(_: isize, data: Export, expected: Option<u64>) -> R<()> {
    let cb = clipboard();
    let formats = match data {
        Export::Remote(t) => vec![(REMOTE_FORMAT, t)],
        Export::Files(paths) => {
            let urls = paths
                .iter()
                .map(|p| {
                    url::Url::from_file_path(p)
                        .map(|u| u.to_string())
                        .map_err(|_| INVALID)
                })
                .collect::<Result<Vec<_>, _>>()?;
            vec![
                (URIS, format!("{}\r\n", urls.join("\r\n"))),
                (GNOME, format!("copy\n{}", urls.join("\n"))),
                (KDE, "0".into()),
            ]
        }
    };
    let entries = formats
        .iter()
        .enumerate()
        .map(|(i, (name, _))| TargetEntry::new(name, TargetFlags::empty(), i as u32))
        .collect::<Vec<_>>();
    if expected.is_some_and(|s| s != stamp()) {
        return Err(CHANGED.into());
    }
    if !cb.set_with_data(&entries, move |_, sel, i| {
        if let Some((_, payload)) = formats.get(i as usize) {
            sel.set(&sel.target(), 8, payload.as_bytes());
        }
    }) {
        return Err("复制文件失败".into());
    }
    GENERATION.set(GENERATION.get().wrapping_add(1));
    Ok(())
}
#[cfg(test)]
pub(super) fn test_owner() -> isize {
    0
}

#[test]
#[ignore = "disposable X11 desktop with an actual file manager"]
fn manager_clipboard() {
    use std::{
        env, fs,
        time::{Duration, Instant},
    };
    let Some(dir) = env::var_os("EASE_MANAGER_ROOT") else {
        return;
    };
    assert_eq!(env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
    assert_eq!(env::var("EASE_DISPOSABLE_DESKTOP").as_deref(), Ok("1"));
    gtk::init().unwrap();
    let root = std::path::PathBuf::from(dir);
    let source = root.join("EaseSample");
    let mut expected = vec![
        source.join("测试 样本.txt"),
        source.join("empty"),
        source.join("folder"),
    ];
    expected.sort();
    fn wait(mut ready: impl FnMut() -> bool, step: &str) {
        let deadline = Instant::now() + Duration::from_secs(25);
        loop {
            while gtk::events_pending() {
                gtk::main_iteration_do(false);
            }
            if ready() {
                return;
            }
            assert!(Instant::now() < deadline, "Timed out waiting for {step}");
            std::thread::sleep(Duration::from_millis(40));
        }
    }
    for cut in [false, true] {
        let mut last = None;
        wait(
            || {
                let Ok(f) = formats() else { return false };
                if !f.files {
                    return false;
                }
                let mut got = read(0, f).unwrap();
                got.paths.sort();
                if last != Some(f.stamp) {
                    println!(
                        "Reading current file manager response, cut={}, paths={:?}",
                        got.cut, got.paths
                    );
                    last = Some(f.stamp);
                }
                got.cut == cut && got.paths == expected
            },
            if cut { "cut" } else { "copy" },
        );
        fs::write(root.join(if cut { "cut-ok" } else { "copy-ok" }), b"1").unwrap();
        println!("Read real manager selection, cut={cut}, 3 items");
    }
    wait(|| root.join("ready").exists(), "destination directory");
    write(0, Export::Files(expected.clone()), None).unwrap();
    fs::write(root.join("paste"), b"1").unwrap();
    let dest = root.join("EaseResult");
    wait(
        || {
            dest.join("folder/nested").is_file()
                && dest.join("测试 样本.txt").is_file()
                && dest.join("empty").is_file()
        },
        "manager paste",
    );
    for name in ["测试 样本.txt", "empty", "folder/nested"] {
        assert_eq!(
            fs::read(source.join(name)).unwrap(),
            fs::read(dest.join(name)).unwrap()
        );
    }
    println!("Manager received local copies, originals preserved");
}
