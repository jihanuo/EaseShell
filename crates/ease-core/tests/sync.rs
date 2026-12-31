use anyhow::Result;
use ease_core::{sync::*, Session, Transfer};
use std::{env, fs, sync::atomic::AtomicBool};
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
        for (src, dst) in [
            (&local, &roots[0]),
            (&roots[0], &roots[1]),
            (&roots[1], &dest),
        ] {
            let items = plan(
                src.scan(&[], &stop, |_| {}).await?,
                dst.scan(&[], &stop, |_| {}).await?,
            );
            for c in items.iter().filter(|c| c.action != "keep") {
                dst.apply(src, c, &tr, uuid::Uuid::new_v4()).await?
            }
            assert!(plan(
                src.scan(&[], &stop, |_| {}).await?,
                dst.scan(&[], &stop, |_| {}).await?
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
        local.scan(&[], &stop, |_| {}).await?,
        dest.scan(&[], &stop, |_| {}).await?,
    );
    fs::write(output.join("demo"), b"race")?;
    assert!(dest
        .apply(&local, &changes[0], &tr, uuid::Uuid::new_v4())
        .await
        .is_err());
    assert_eq!(fs::read(output.join("demo"))?, b"race");
    Ok(())
}
