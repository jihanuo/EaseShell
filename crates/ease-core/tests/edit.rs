use anyhow::Result;
use ease_core::{
    editor::{open, save},
    Session,
};
use std::{env, fs, path::PathBuf};

#[tokio::test]
#[ignore = "launch via tests/loopback.py"]
async fn remote_editor() -> Result<()> {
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
    let p = root.join("edit.txt");
    let path = "/edit.txt";
    fs::write(&p, b"one\r\n")?;
    let mut d = open(&s, path, "auto").await?;
    assert_eq!((&*d.text, &*d.eol), ("one\n", "CRLF"));
    let stamp = fs::metadata(&p)?.modified()?;
    fs::write(&p, b"two\r\n")?;
    fs::File::options()
        .write(true)
        .open(&p)?
        .set_modified(stamp)?;
    d.text = "new\n".into();
    assert!(save(&s, path, &d)
        .await
        .unwrap_err()
        .to_string()
        .contains("远端文件已更改"));
    assert_eq!(fs::read(&p)?, b"two\r\n");
    let mut d = open(&s, path, "auto").await?;
    for enc in ["GBK", "UTF-16BE", "UTF-16LE", "UTF-8 BOM", "UTF-8"] {
        d.text = "中文\nhello\n".into();
        d.encoding = enc.into();
        d.revision = save(&s, path, &d).await?;
        let other = open(&s, path, "auto").await?;
        assert_eq!(
            (&other.text, &other.revision, &other.encoding, &other.eol),
            (&d.text, &d.revision, &d.encoding, &d.eol)
        );
    }
    let original = fs::read(&p)?;
    assert_eq!(original, "中文\r\nhello\r\n".as_bytes());
    d.encoding = "GBK".into();
    d.text = "🚀".into();
    assert!(save(&s, path, &d).await.is_err());
    d.encoding = "UTF-8".into();
    d.text = "z".repeat(800000);
    fs::write(root.join("full"), [])?;
    let result = save(&s, path, &d).await;
    fs::remove_file(root.join("full"))?;
    assert!(result.is_err());
    assert_eq!(fs::read(&p)?, original);
    d.text = "ab".into();
    fs::write(root.join("reject-publish"), [])?;
    let result = save(&s, path, &d).await;
    fs::remove_file(root.join("reject-publish"))?;
    assert!(result.is_err());
    assert_eq!(fs::read(&p)?, original);
    assert!(!fs::read_dir(&root)?
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with(".ease-")));
    fs::write(&p, b"a\nb\r\n")?;
    let mixed = open(&s, path, "auto").await?;
    assert_eq!(mixed.eol, "Mixed");
    assert!(save(&s, path, &mixed).await.is_err());
    for raw in [vec![0, 1, 2], vec![255], vec![65; 1048577]] {
        fs::write(&p, raw)?;
        assert!(open(&s, path, "auto").await.is_err());
    }
    fs::remove_file(&p)?;
    assert!(save(&s, path, &d).await.is_err());
    assert!(!p.exists());
    fs::write(&p, b"baseline")?;
    let mut pending = open(&s, path, "auto").await?;
    pending.text = "x".repeat(180000);
    fs::write(root.join("offline"), [])?;
    let started = std::time::Instant::now();
    let interrupted =
        tokio::time::timeout(std::time::Duration::from_secs(25), save(&s, path, &pending)).await;
    fs::remove_file(root.join("offline"))?;
    let interrupted = interrupted?;
    assert!(interrupted.is_err());
    println!("Disconnected save returned in {:?}", started.elapsed());
    assert_eq!(fs::read(&p)?, b"baseline");
    assert_eq!(pending.text.len(), 180000);
    Ok(())
}
