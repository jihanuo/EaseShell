use anyhow::{Context, Result};
use ease_core::{sync::*, Session, Transfer};
use std::{
    env, fs,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

#[tokio::test]
#[ignore = "tests/loopback.py"]
async fn opaque_handles_in_large_scan() -> Result<()> {
    // AsyncSSH assigns four-byte handles. File and directory handles on their
    // respective channels cross 0x80 here, which is not valid UTF-8 on its own.
    let base = std::path::PathBuf::from(env::var("EASE_TMP")?).join("remote/batch");
    fs::create_dir(&base)?;
    for i in 0..135 {
        fs::write(base.join(format!("item-{i}.txt")), format!("content {i}"))?;
        fs::create_dir(base.join(format!("folder-{i}")))?;
    }
    let ssh = Session::login(
        "127.0.0.1",
        env::var("EASE_PORT")?.parse()?,
        "demo",
        env::var("EASE_FP")?,
        env::var("EASE_PASSWORD")?,
        None,
    )
    .await?;
    let stop = AtomicBool::new(false);
    let local = Root::Local(base);
    let expected = local.scan(None, &[], &stop, |_| {}).await?;
    assert_eq!(expected.len(), 270);
    let remote = Root::remote(ssh.sftp().await?, "/batch".into()).await?;
    let mut cache = Cache::new();
    for round in 1..=2 {
        let seen = AtomicUsize::new(0);
        let actual = remote
            .scan_cached(
                Some(&ssh),
                &[],
                &stop,
                |n| seen.store(n, Ordering::Relaxed),
                &mut cache,
            )
            .await
            .with_context(|| {
                format!(
                    "scan {round} after {} entries",
                    seen.load(Ordering::Relaxed)
                )
            })?;
        assert_eq!(actual, expected);
        assert_eq!(cache.len(), 135);
    }

    let changing = std::path::PathBuf::from(env::var("EASE_TMP")?).join("remote/scan-change");
    fs::create_dir(&changing)?;
    fs::write(changing.join("item.txt"), b"abc")?;
    let remote = Root::remote(ssh.sftp().await?, "/scan-change".into()).await?;
    let mut cache = Cache::new();
    let err = remote
        .scan_cached(Some(&ssh), &[], &stop, |_| {}, &mut cache)
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("File changed during scan"),
        "{err}"
    );
    assert!(cache.is_empty());
    Ok(())
}

#[tokio::test]
#[ignore = "tests/loopback.py"]
async fn sync_three_routes() -> Result<()> {
    async fn server(port: &str, pin: &str) -> Result<Session> {
        Session::login(
            "127.0.0.1",
            env::var(port)?.parse()?,
            "demo",
            env::var(pin)?,
            env::var("EASE_PASSWORD")?,
            None,
        )
        .await
    }
    let a = server("EASE_PORT", "EASE_FP").await?;
    let b = server("EASE_SECOND_PORT", "EASE_SECOND_PIN").await?;
    let mut roots = vec![];
    for h in [&a, &b] {
        let s = h.sftp().await?;
        s.create_dir("/sync-test").await?;
        roots.push(Root::remote(s, "/sync-test".into()).await?)
    }
    let dir = std::path::PathBuf::from(env::var("EASE_TMP")?).join("sync-local");
    fs::create_dir_all(dir.join("中文 a/empty"))?;
    fs::write(dir.join("中文 a/zero"), [])?;
    fs::write(dir.join("demo"), b"abcd")?;
    let output = dir.with_file_name("sync-output");
    fs::create_dir(&output)?;
    fs::write(output.join("keep"), b"retain")?;
    let local = Root::Local(dir.clone());
    let dest = Root::Local(output.clone());
    let stop = AtomicBool::new(false);
    let tr = Transfer {
        pause: None,
        cancel: &stop,
        progress: &|_, _| {},
    };
    for round in 0..2 {
        if round == 1 {
            fs::write(dir.join("demo"), b"efgh")?
        }
        for (src, dst, sa, sb) in [
            (&local, &roots[0], None, Some(&a)),
            (&roots[0], &roots[1], Some(&a), Some(&b)),
            (&roots[1], &dest, Some(&b), None),
        ] {
            let items = plan(
                src.scan(sa, &[], &stop, |_| {}).await?,
                dst.scan(sb, &[], &stop, |_| {}).await?,
            );
            for c in items.iter().filter(|c| c.action != "keep") {
                dst.apply(src, c, &tr, uuid::Uuid::new_v4()).await?
            }
            assert!(plan(
                src.scan(sa, &[], &stop, |_| {}).await?,
                dst.scan(sb, &[], &stop, |_| {}).await?
            )
            .iter()
            .all(|c| c.action == "keep"));
        }
    }
    assert!(output.join("中文 a/empty").is_dir());
    assert_eq!(fs::read(output.join("keep"))?, b"retain");
    assert_eq!(fs::read(output.join("demo"))?, b"efgh");
    fs::write(dir.join("demo"), b"next")?;
    let changes = plan(
        local.scan(None, &[], &stop, |_| {}).await?,
        dest.scan(None, &[], &stop, |_| {}).await?,
    );
    fs::write(output.join("demo"), b"race")?;
    assert!(dest
        .apply(&local, &changes[0], &tr, uuid::Uuid::new_v4())
        .await
        .is_err());
    assert_eq!(fs::read(output.join("demo"))?, b"race");
    Ok(())
}

#[test]
fn conflicting_parent_blocks_descendants() {
    let a = Tree::from([
        ("root".into(), Mark::Directory),
        ("root/file".into(), Mark::File(0, [0; 32])),
    ]);
    let b = Tree::from([("root".into(), Mark::File(1, [1; 32]))]);
    let rows = plan(a, b);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|r| r.action == "blocked"));
}
#[tokio::test]
async fn scan_filters_cancellation_and_cache() -> Result<()> {
    let d = env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    fs::create_dir(&d)?;
    fs::write(d.join("a"), b"123")?;
    fs::write(d.join("skip.log"), b"456")?;
    let stop = AtomicBool::new(false);
    let r = Root::Local(d.clone());
    let mut cache = Cache::new();
    let skip = ["*.log".into()];
    let first = r
        .scan_cached(None, &skip, &stop, |_| {}, &mut cache)
        .await?;
    assert_eq!(first.len(), 1);
    assert_eq!(
        first,
        r.scan_cached(None, &skip, &stop, |_| {}, &mut cache)
            .await?
    );
    assert!(r
        .scan(None, &[], &AtomicBool::new(true), |_| {})
        .await
        .is_err());
    fs::write(d.join(".ease-test.part"), b"old")?;
    assert!(r.scan(None, &[], &stop, |_| {}).await.is_err());
    assert_eq!(fs::read(d.join(".ease-test.part"))?, b"old");
    fs::remove_dir_all(d)?;
    Ok(())
}
