#![cfg(target_os = "linux")]

use std::{env, fs, path::PathBuf};

// Paired with tests/linux-picker.sh on a fresh X server and private D-Bus.
#[tokio::test]
#[ignore = "requires a disposable Linux desktop and a dialog driver"]
async fn portal_file_and_folder() {
    assert_eq!(env::var("EASE_DISPOSABLE_DESKTOP").as_deref(), Ok("1"));
    let root = PathBuf::from(env::var_os("EASE_PICKER_ROOT").expect("test folder"));
    let sample = root.join("sample file.txt");
    let file = rfd::AsyncFileDialog::new()
        .set_directory(&root)
        .set_title("EaseShell file probe")
        .pick_file()
        .await
        .expect("file picker did not return the test file");
    assert_eq!(fs::canonicalize(file.path()).unwrap(), sample);
    assert_eq!(fs::read(file.path()).unwrap(), b"EaseShell preview");

    let cancelled = rfd::AsyncFileDialog::new()
        .set_directory(&root)
        .set_title("EaseShell folder probe")
        .pick_folder()
        .await;
    assert!(cancelled.is_none(), "cancel must leave the folder unset");
}
