use anyhow::Result;
use ease_core::{Pause, Session, Transfer};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::{env, fs, path::PathBuf};

#[tokio::test]
#[ignore = "launch via tests/loopback.py"]
async fn pause_and_verify() -> Result<()> {
    let session = Session::login(
        "127.0.0.1",
        env::var("EASE_PORT")?.parse()?,
        "demo",
        env::var("EASE_FP")?,
        env::var("EASE_PASSWORD")?,
        None,
    )
    .await?;
    let s = session.sftp().await?;

    let root = PathBuf::from(env::var("EASE_TMP")?).join("remote");

    let local = root.parent().unwrap().join("local.bin");
    let download = root.parent().unwrap().join("download.bin");
    let bytes = vec![23u8; 786432];
    fs::write(&local, &bytes)?;
    let paused = Arc::new(tokio::sync::Notify::new());
    let ready = paused.clone();
    let gate = Pause::new(move |state| {
        if state == "paused" {
            ready.notify_one()
        }
    });
    let cancel = AtomicBool::new(false);
    let ticks = AtomicBool::new(false);
    let job = Transfer {
        pause: Some(&gate),
        cancel: &cancel,
        progress: &|n, _| {
            if n >= 65536 && !ticks.swap(true, Ordering::SeqCst) {
                gate.request(true)
            }
        },
    };
    let resume = || async {
        tokio::time::timeout(std::time::Duration::from_secs(6), paused.notified()).await?;
        assert!(gate.requested());
        gate.request(false);
        Ok::<(), anyhow::Error>(())
    };
    tokio::try_join!(job.upload(&s, &local, "/", "ok.bin"), resume())?;
    assert_eq!(fs::read(root.join("ok.bin"))?, bytes);
    ticks.store(false, Ordering::SeqCst);
    tokio::try_join!(job.download(&s, "/ok.bin", &download), resume())?;
    assert_eq!(fs::read(&download)?, bytes);
    fs::remove_file(&download)?;
    for change_src in [true, false] {
        ticks.store(false, Ordering::SeqCst);
        fs::write(&local, &bytes)?;
        // An interrupted operation may have left a different temporary file.
        let before: Vec<_> = fs::read_dir(&root)?
            .flatten()
            .map(|entry| entry.path())
            .collect();
        let tamper = async {
            tokio::time::timeout(std::time::Duration::from_secs(6), paused.notified()).await?;
            let file = if change_src {
                local.clone()
            } else {
                fs::read_dir(&root)?
                    .flatten()
                    .map(|f| f.path())
                    .find(|p| !before.contains(p) && p.extension().is_some_and(|v| v == "part"))
                    .unwrap()
            };
            use std::io::Write;
            fs::OpenOptions::new()
                .write(true)
                .open(file)?
                .write_all(&[9])?;
            gate.request(false);
            Ok::<(), anyhow::Error>(())
        };
        let blocked = async {
            let reason = job
                .upload(&s, &local, "/", "blocked.bin")
                .await
                .unwrap_err()
                .to_string();
            assert!(reason.contains("已传输内容发生变化"), "{reason}");
            assert!(!root.join("blocked.bin").exists());
            Ok::<(), anyhow::Error>(())
        };
        tokio::try_join!(blocked, tamper)?;
    }
    ticks.store(false, Ordering::SeqCst);
    let stop = async {
        tokio::time::timeout(std::time::Duration::from_secs(6), paused.notified()).await?;
        cancel.store(true, Ordering::SeqCst);
        Ok::<(), anyhow::Error>(())
    };
    let aborted = async {
        assert!(job
            .download(&s, "/ok.bin", &download)
            .await
            .unwrap_err()
            .to_string()
            .contains("已取消"));
        assert!(!download.exists());
        Ok::<(), anyhow::Error>(())
    };
    tokio::try_join!(stop, aborted)?;
    Ok(())
}
