use anyhow::{ensure, Result};
use ease_core::*;
use std::{
    env,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};
use tokio::time::{timeout, Duration};
#[tokio::test]
#[ignore = "launch via tests/loopback.py"]
async fn resume_roundtrip() -> Result<()> {
    async fn login() -> Result<Session> {
        Session::login(
            "127.0.0.1",
            env::var("EASE_PORT")?.parse()?,
            "demo",
            env::var("EASE_FP")?,
            env::var("EASE_PASSWORD")?,
            None,
        )
        .await
    }
    let local = PathBuf::from(env::var("EASE_TMP")?);
    set_resume_directory(local.join("checkpoints"));
    let remote = local.join("remote");
    let bytes: Vec<u8> = (0..512 * 1024).map(|i| (i % 251) as u8).collect();
    let src = local.join("source.bin");
    let dst = local.join("output.bin");
    std::fs::write(&src, &bytes)?;
    let checks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let observed = checks.clone();
    let gate = Pause::new(move |phase| {
        if phase == "checking" {
            observed.fetch_add(1, Ordering::Relaxed);
        }
    })
    .resumable("fixture".into());
    let transfer = Transfer {
        pause: Some(&gate),
        cancel: &AtomicBool::new(false),
        progress: &|_, _| {},
    };
    let first = login().await?;
    std::fs::write(remote.join("offline"), [])?;
    ensure!(transfer
        .upload(&first.sftp().await?, &src, "/", "source.bin")
        .await
        .is_err());
    std::fs::remove_file(remote.join("offline"))?;
    let second = login().await?;
    let s = second.sftp().await?;
    transfer.upload(&s, &src, "/", "source.bin").await?;
    ensure!(std::fs::read(remote.join("source.bin"))? == bytes);
    std::fs::write(remote.join("interrupt-download"), [])?;
    ensure!(transfer.download(&s, "/source.bin", &dst).await.is_err());
    std::fs::remove_file(remote.join("interrupt-download"))?;
    let third = login().await?;
    transfer
        .download(&third.sftp().await?, "/source.bin", &dst)
        .await?;
    ensure!(std::fs::read(dst)? == bytes);
    ensure!(checks.load(Ordering::Relaxed) == 2);
    ensure!(transfer.matches_upload(&third, &src, "/source.bin").await?);
    let lost = transfer
        .upload(
            &third.sftp().await?,
            &src,
            "/",
            "resume-lost-confirmation.bin",
        )
        .await;
    ensure!(lost.is_err());
    ensure!(
        transfer
            .matches_upload(&third, &src, "/resume-lost-confirmation.bin")
            .await?
    );
    std::fs::write(&src, vec![0; bytes.len()])?;
    ensure!(!transfer.matches_upload(&third, &src, "/source.bin").await?);
    Ok(())
}
#[tokio::test]
#[ignore = "launch via tests/loopback.py"]
async fn monitored_session() -> Result<()> {
    let session = Session::login(
        "127.0.0.1",
        env::var("EASE_PORT")?.parse()?,
        "demo",
        env::var("EASE_FP")?,
        env::var("EASE_PASSWORD")?,
        None,
    )
    .await?;
    let term = session.shell(80, 24).await?;
    let port = env::var("EASE_PORT")?.parse()?;
    let pin = identity_via("127.0.0.1", port, Duration::from_secs(5), Some(&session))
        .await?
        .fingerprint;
    ensure!(pin == env::var("EASE_FP")?);
    let nested = Session::configured_via(
        "127.0.0.1",
        port,
        "demo",
        pin,
        Authentication::Password(env::var("EASE_PASSWORD")?),
        ConnectionOptions::default(),
        Some(&session),
    )
    .await?;
    ensure!(!list(&nested.sftp().await?, "/").await?.is_empty());
    nested.disconnect().await?;
    let sftp = session.sftp().await?;
    ensure!(session.monitor("sample").await?.starts_with("@cpu"));
    ensure!(session.monitor("disks").await?.contains("38%"));
    ensure!(session.monitor("custom").await.is_err());
    ensure!(!list(&sftp, "/").await?.is_empty());
    term.close().await?;
    session.disconnect().await?;
    Ok(())
}
#[tokio::test]
#[ignore = "launch via tests/loopback.py"]
async fn file_actions() -> Result<()> {
    use operations::{apply, Action::*, Change};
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
    let t = Transfer {
        pause: None,
        cancel: &AtomicBool::new(false),
        progress: &|_, _| {},
    };
    s.create_dir("/ops").await?;
    s.create_dir("/find").await?;
    s.create_dir("/find/nested").await?;
    let mut sample = s.create("/find/nested/示例文件.txt").await?;
    sample.write_all(b"test").await?;
    sample.shutdown().await?;
    s.create("/find/empty.txt").await?.shutdown().await?;
    let query = search::Query {
        root: "/find".into(),
        pattern: "*.TXT".into(),
        min: Some(1),
        max: Some(5),
    };
    let mut results = vec![];
    let report = search::find(&s, &query, &AtomicBool::new(false), |page| {
        results.extend(page);
        true
    })
    .await?;
    assert_eq!(report.matches, 1);
    assert_eq!(results[0].entry.name, "示例文件.txt");
    assert_eq!(results[0].dir, "/find/nested");
    let cancelled = search::find(&s, &query, &AtomicBool::new(true), |_| {
        panic!("no late page")
    })
    .await?;
    assert!(cancelled.cancelled && cancelled.visited == 0);
    let mut c = Change {
        action: Create,
        dir: "/ops".into(),
        items: vec![],
        name: "../bad".into(),
        destination: "/ops".into(),
        mode: "".into(),
    };
    assert!(apply(&s, &c, &t).await.is_err());
    c.name = "测试 1.txt".into();
    apply(&s, &c, &t).await?;
    assert!(apply(&s, &c, &t).await.is_err());
    c.items = list(&s, "/ops").await?;
    s.write("/ops/测试 1.txt", &vec![42u8; 130000]).await?;
    c.action = Remove;
    assert!(apply(&s, &c, &t).await.is_err());
    c.items = list(&s, "/ops").await?;
    c.action = Rename;
    c.name = "one".into();
    apply(&s, &c, &t).await?;
    c.items = list(&s, "/ops").await?;
    c.action = Chmod;
    c.mode = "888".into();
    assert!(apply(&s, &c, &t).await.is_err());
    for mode in ["444", "666"] {
        c.mode = mode.into();
        apply(&s, &c, &t).await?;
        c.items = list(&s, "/ops").await?;
    }
    c.action = Copy;
    c.name = "two".into();
    let stop = AtomicBool::new(false);
    let cancel_copy = Transfer {
        pause: None,
        cancel: &stop,
        progress: &|_, _| stop.store(true, Ordering::Relaxed),
    };
    assert!(apply(&s, &c, &cancel_copy)
        .await
        .unwrap_err()
        .to_string()
        .contains("取消"));
    assert_eq!(list(&s, "/ops").await?.len(), 1);
    apply(&s, &c, &t).await?;
    assert!(apply(&s, &c, &t).await.is_err());
    assert_eq!(s.read("/ops/two").await?, vec![42u8; 130000]);
    s.create_dir("/dst").await?;
    c.items = list(&s, "/ops").await?;
    c.action = Move;
    c.destination = "/dst".into();
    use tokio::io::AsyncWriteExt;
    let mut existing = s.create("/dst/two").await?;
    existing.write_all(b"keep").await?;
    existing.shutdown().await?;
    assert!(apply(&s, &c, &t).await.is_err());
    assert_eq!(s.read("/dst/two").await?, b"keep");
    assert_eq!(list(&s, "/ops").await?.len(), 2);
    s.remove_file("/dst/two").await?;
    apply(&s, &c, &t).await?;
    assert!(list(&s, "/ops").await?.is_empty());
    c.dir = "/".into();
    c.items = list(&s, "/")
        .await?
        .into_iter()
        .filter(|e| e.name == "dst")
        .collect();
    c.action = Remove;
    assert!(apply(&s, &c, &t).await.is_err());
    c.action = Copy;
    assert!(apply(&s, &c, &t).await.is_err());
    c.destination = "/ops".into();
    c.name = "copy".into();
    apply(&s, &c, &t).await?;
    assert_eq!(s.read("/ops/copy/one").await?, vec![42u8; 130000]);
    c.action = Remove;
    c.dir = "/dst".into();
    c.items = list(&s, "/dst").await?;
    apply(&s, &c, &t).await?;
    assert!(list(&s, "/dst").await?.is_empty());
    c.dir = "/".into();
    c.items = list(&s, "/")
        .await?
        .into_iter()
        .filter(|e| e.name == "dst")
        .collect();
    apply(&s, &c, &t).await?;
    s.close().await?;
    session.disconnect().await?;
    Ok(())
}

#[tokio::test]
#[ignore = "launch via tests/loopback.py"]
async fn download_requires_a_regular_file() -> Result<()> {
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
    let t = Transfer {
        pause: None,
        cancel: &AtomicBool::new(false),
        progress: &|_, _| {},
    };
    let root = PathBuf::from(env::var("EASE_TMP")?);
    let remote = root.join("remote");
    let folder = remote.join("special");
    std::fs::create_dir(&folder)?;
    let flag = remote.join("simulate-special");
    std::fs::write(&flag, [])?;
    let output = root.join("ordinary-copy");
    for name in ["link", "socket", "device", "pipe"] {
        std::fs::write(folder.join(name), b"x")?;
        let src = format!("/special/{name}");
        let meta = s.symlink_metadata(&src).await?;
        assert!(!meta.file_type().is_file() && !meta.file_type().is_dir());
        let error = t.download(&s, &src, &output).await.unwrap_err();
        assert!(error.to_string().contains("不支持链接"), "{error}");
        assert!(!output.exists());
    }
    std::fs::remove_file(flag)?;
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("link", folder.join("shortcut"))?;
        let entries = list(&s, "/special").await?;
        let link = entries.iter().find(|e| e.name == "shortcut").unwrap();
        assert!(!link.dir && !link.regular && link.mode.starts_with('l'));
        assert!(t.download(&s, "/special/shortcut", &output).await.is_err());
        assert!(!output.exists());
    }
    t.download(&s, "/special/link", &output).await?;
    assert_eq!(std::fs::read(&output)?, b"x");
    s.close().await?;
    session.disconnect().await?;
    Ok(())
}

async fn latency(term: &mut Pty, label: &str) -> Result<()> {
    let mut times = Vec::new();
    for n in 0..200 {
        let token = format!("check{n}!");
        let start = std::time::Instant::now();
        term.data(format!("{token}\r").as_bytes()).await?;
        let mut response = String::new();
        while let Some(msg) = term.wait().await {
            if let Frame::Data { data } = msg {
                response.push_str(&String::from_utf8_lossy(&data));
                if response.contains(&format!("received {token}")) {
                    break;
                }
            }
        }
        ensure!(response.contains(&format!("received {token}")));
        times.push(start.elapsed().as_micros());
    }
    times.sort();
    println!("{label} 200 samples p95={} us", times[189]);
    Ok(())
}

#[tokio::test]
#[ignore = "launch via tests/loopback.py"]
async fn loopback() -> Result<()> {
    timeout(Duration::from_secs(300), run()).await?
}
async fn run() -> Result<()> {
    let host = "127.0.0.1";
    let port = env::var("EASE_PORT")?.parse()?;
    let password = env::var("EASE_PASSWORD")?;
    let root = PathBuf::from(env::var("EASE_TMP")?);
    let pin = probe(host, port).await?;
    ensure!(pin == env::var("EASE_FP")?);
    let options = ease_core::ConnectionOptions {
        timeout: Duration::from_secs(5),
        keepalive: None,
    };
    let peer = ease_core::identity_with_timeout(host, port, options.timeout).await?;
    ensure!(peer.fingerprint == pin);
    let selected = Session::configured(
        host,
        port,
        "demo",
        pin.clone(),
        ease_core::Authentication::Password(password.clone()),
        options,
    )
    .await?;
    selected.disconnect().await?;
    assert!(
        Session::login(host, port, "demo", "wrong".into(), password.clone(), None)
            .await
            .is_err()
    );
    let k = PathBuf::from(env::var("EASE_KEY")?);
    let keyed = Session::login(host, port, "demo", pin.clone(), password.clone(), Some(&k)).await?;
    keyed.disconnect().await?;
    let document = std::fs::read_to_string(&k)?;
    let authorized =
        Session::login_document(host, port, "demo", pin.clone(), password.clone(), &document)
            .await?;
    authorized.disconnect().await?;
    let ssh = Session::login(host, port, "demo", pin.clone(), password.clone(), None).await?;
    let mut term = ssh.shell(100, 30).await?;
    term.window_change(80, 24, 0, 0).await?;
    term.data(&b"ping\r"[..]).await?;
    let mut output = String::new();
    timeout(Duration::from_secs(8), async {
        while let Some(msg) = term.wait().await {
            if let Frame::Data { data } = msg {
                output.push_str(&String::from_utf8_lossy(&data));
                if output.contains("received ping") {
                    break;
                }
            }
        }
    })
    .await?;
    ensure!(output.contains("received ping"));
    let s = ssh.sftp().await?;
    let dir = s.canonicalize(".").await?;
    ensure!(list(&s, &dir)
        .await?
        .iter()
        .any(|e| e.name == "welcome.txt"));
    if env::var("EASE_LARGE").as_deref() == Ok("1") {
        use std::io::Write;
        let source = root.join("big-source");
        let mut f = std::fs::File::create(&source)?;
        let mut block = vec![0x53; 1024 * 1024];
        for i in 0..1024u32 {
            block[..4].copy_from_slice(&i.to_le_bytes());
            f.write_all(&block)?;
        }
        drop(f);
        let flag = AtomicBool::new(false);
        let ready = tokio::sync::Notify::new();
        let tick = |n: u64, _: u64| {
            if n == 65536 {
                ready.notify_one()
            }
            if n.is_multiple_of(128 * 1024 * 1024) {
                println!("{} MiB", n >> 20)
            }
        };
        let big = Transfer {
            pause: None,
            cancel: &flag,
            progress: &tick,
        };
        latency(&mut term, "idle").await?;
        let start = std::time::Instant::now();
        let echo = async {
            ready.notified().await;
            latency(&mut term, "upload").await?;
            term.data(&b"active\r"[..]).await?;
            let mut text = String::new();
            while let Some(msg) = term.wait().await {
                if let Frame::Data { data } = msg {
                    text.push_str(&String::from_utf8_lossy(&data));
                    if text.contains("received active") {
                        println!("PTY responsive during upload");
                        return Ok::<_, anyhow::Error>(());
                    }
                }
            }
            anyhow::bail!("no concurrent PTY response")
        };
        tokio::try_join!(big.upload(&s, &source, &dir, "big.bin"), async {
            timeout(Duration::from_secs(10), echo).await?
        })?;
        println!("upload {:.2} MiB/s", 1024. / start.elapsed().as_secs_f64());
        let start = std::time::Instant::now();
        big.download(&s, &child(&dir, "big.bin")?, &root.join("big-copy"))
            .await?;
        println!(
            "download {:.2} MiB/s",
            1024. / start.elapsed().as_secs_f64()
        );
    }
    #[cfg(windows)]
    {
        let sample = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-Command",
                &format!("(Get-Process -Id {}).PeakWorkingSet64", std::process::id()),
            ])
            .output()?;
        println!(
            "Core peak working set bytes: {}",
            String::from_utf8_lossy(&sample.stdout)
        );
    }
    term.close().await?;
    let cancel = AtomicBool::new(false);
    let transfer = Transfer {
        pause: None,
        cancel: &cancel,
        progress: &|_, _| {},
    };
    let path = root.join("data");
    for (name, n) in [("empty", 0), ("中文 ' 1.bin", 2 * 1024 * 1024 + 7)] {
        let data: Vec<_> = (0..n).map(|i| (i % 251) as u8).collect();
        std::fs::write(&path, &data)?;
        transfer.upload(&s, &path, &dir, name).await?;
        assert!(transfer.upload(&s, &path, &dir, name).await.is_err());
        let dest = root.join(name);
        transfer.download(&s, &child(&dir, name)?, &dest).await?;
        assert!(transfer
            .download(&s, &child(&dir, name)?, &dest)
            .await
            .is_err());
        assert_eq!(std::fs::read(&dest)?, data);
        let staged = root.join("document-cache");
        transfer
            .stage_download(&s, &child(&dir, name)?, &staged)
            .await?;
        assert_eq!(std::fs::read(&staged)?, data);
        std::fs::write(&staged, b"existing")?;
        assert!(transfer
            .stage_download(&s, &child(&dir, name)?, &staged)
            .await
            .is_err());
        assert_eq!(std::fs::read(&staged)?, b"existing");
        std::fs::remove_file(staged)?;
    }
    let other = Session::login(
        host,
        env::var("EASE_SECOND_PORT")?.parse()?,
        "demo",
        env::var("EASE_SECOND_PIN")?,
        password.clone(),
        None,
    )
    .await?;
    let b = other.sftp().await?;
    let source_b = root.join("second-source");
    std::fs::write(&source_b, b"second")?;
    tokio::try_join!(
        transfer.upload(&s, &path, &dir, "same.bin"),
        transfer.upload(&b, &source_b, &dir, "same.bin")
    )?;
    ensure!(std::fs::read(root.join("remote/same.bin"))? == std::fs::read(&path)?);
    ensure!(std::fs::read(root.join("other/same.bin"))? == b"second");
    other.disconnect().await?;
    println!("Two distinct hosts with identical destination paths stayed isolated");
    let abort = Transfer {
        pause: None,
        cancel: &cancel,
        progress: &|_, _| cancel.store(true, Ordering::Relaxed),
    };
    assert!(abort.upload(&s, &path, &dir, "cancel.bin").await.is_err());
    ensure!(cancel.load(Ordering::Relaxed));
    ensure!(!list(&s, &dir)
        .await?
        .iter()
        .any(|e| e.name == "cancel.bin" || e.name.ends_with(".part")));
    cancel.store(false, Ordering::Relaxed);
    let remote = root.join("remote");
    std::fs::write(remote.join("full"), [])?;
    ensure!(transfer.upload(&s, &path, &dir, "full.bin").await.is_err());
    std::fs::remove_file(remote.join("full"))?;
    ensure!(!remote.join("full.bin").exists());
    println!("Simulated storage full passed");
    let missing_ack = transfer
        .upload(&s, &path, &dir, "lost-confirmation.bin")
        .await
        .unwrap_err();
    ensure!(missing_ack.to_string().contains("核对"));
    ensure!(std::fs::read(root.join("remote/lost-confirmation.bin"))? == std::fs::read(&path)?);
    println!("Lost commit acknowledgement reported for manual verification");
    println!("Disconnect test on same SSH connection started");
    let s = ssh.sftp().await?;
    std::fs::write(remote.join("offline"), [])?;
    let failure = timeout(
        Duration::from_secs(55),
        transfer.upload(&s, &path, &dir, "broken.bin"),
    )
    .await?
    .unwrap_err();
    println!("Interrupted upload returned: {failure}");
    std::fs::remove_file(remote.join("offline"))?;
    ensure!(!remote.join("broken.bin").exists());
    let fresh = Session::login(host, port, "demo", pin, password, None).await?;
    let fs = fresh.sftp().await?;
    transfer.upload(&fs, &path, &dir, "broken.bin").await?;
    ensure!(std::fs::read(remote.join("broken.bin"))? == std::fs::read(path)?);
    println!("Disconnect and explicit fresh retry passed");
    fresh.disconnect().await?;
    Ok(())
}
#[test]
fn paths() {
    for bad in ["", "..", ".", "a/b", "a\\b", "a\0b"] {
        assert!(child("/", bad).is_err())
    }
    assert_eq!(child("/", "日志").unwrap(), "/日志")
}
