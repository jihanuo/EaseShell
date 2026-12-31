//! Isolated from the normal loopback suite: fault switches affect a whole fixture.
use anyhow::Result;
use ease_core::{sync::*, Session, Transfer};
use std::{
    env, fs,
    sync::atomic::{AtomicBool, Ordering},
};
#[tokio::test]
#[ignore = "launch via tests/loopback.py with a separate fixture"]
async fn target_survives_write_failures() -> Result<()> {
    let dir = std::path::PathBuf::from(env::var("EASE_TMP")?);
    let remote = dir.join("remote");
    let src = dir.join("fault-input");
    fs::create_dir(&src)?;
    fs::write(src.join("data"), vec![7u8; 512 * 1024])?;
    fs::create_dir(remote.join("fault-test"))?;
    let dst = remote.join("fault-test/data");
    fs::write(&dst, b"original")?;
    let source = Root::Local(src);
    for fault in ["full", "cancel", "offline"] {
        let session = Session::login(
            "127.0.0.1",
            env::var("EASE_PORT")?.parse()?,
            "demo",
            env::var("EASE_FP")?,
            env::var("EASE_PASSWORD")?,
            None,
        )
        .await?;
        let target = Root::remote(session.sftp().await?, "/fault-test".into()).await?;
        let stop = AtomicBool::new(false);
        let changes = plan(
            source.scan(None, &[], &stop, |_| {}).await?,
            target.scan(Some(&session), &[], &stop, |_| {}).await?,
        );
        assert_eq!(changes.len(), 1);
        let tr = Transfer {
            pause: None,
            cancel: &stop,
            progress: &|done, _| {
                if fault == "cancel" && done > 0 {
                    stop.store(true, Ordering::Relaxed);
                }
            },
        };
        fs::write(remote.join(fault), b"1")?;
        let res = target
            .apply(&source, &changes[0], &tr, uuid::Uuid::new_v4())
            .await;
        fs::remove_file(remote.join(fault))?;
        assert!(res.is_err(), "fault not triggered: {fault}");
        assert_eq!(fs::read(&dst)?, b"original");
    }
    Ok(())
}
