use anyhow::{ensure, Result};
use ease_core::{list, probe, Frame, Session, Transfer};
use std::{env, path::PathBuf, sync::atomic::AtomicBool, time::Duration};
use tokio::time::timeout;

#[tokio::test]
#[ignore = "requires an explicitly authorized SSH target and trusted fingerprint"]
async fn openssh() -> Result<()> {
    let host = env::var("EASE_HOST")?;
    let port = env::var("EASE_PORT")?.parse()?;
    let user = env::var("EASE_USER")?;
    let key = PathBuf::from(env::var("EASE_KEY")?);
    let pin = probe(&host, port).await?;
    ensure!(
        env::var("EASE_TRUST")?.split_whitespace().any(|s| s == pin),
        "untrusted key"
    );
    let ssh = Session::login(&host, port, &user, pin, String::new(), Some(&key)).await?;
    let mut term = ssh.shell(90, 28).await?;
    term.window_change(104, 32, 0, 0).await?;
    term.data(&b"printf 'EASE_%s\\n' OK; stty size\r"[..])
        .await?;
    let mut output = String::new();
    timeout(Duration::from_secs(10), async {
        while let Some(msg) = term.wait().await {
            if let Frame::Data { data } = msg {
                output.push_str(&String::from_utf8_lossy(&data));
                if output.contains("EASE_OK") && output.contains("32 104") {
                    break;
                }
            }
        }
    })
    .await?;
    ensure!(output.contains("EASE_OK") && output.contains("32 104"));
    println!("Pinned SSH, key auth, PTY and resize passed");
    let s = ssh.sftp().await?;
    let name = format!(".ease-m1-{}", uuid::Uuid::new_v4());
    let dir = format!("{}/{}", s.canonicalize(".").await?, name);
    let local = env::temp_dir().join(&name);
    let src = local.join("source");
    let dst = local.join("copy");
    let file = "中文 test.bin";
    let remote = format!("{dir}/{file}");
    let data: Vec<_> = (0..1048583).map(|n| (n % 251) as u8).collect();
    s.create_dir(&dir).await?;
    let result: Result<()> = async {
        std::fs::create_dir(&local)?;
        std::fs::write(&src, &data)?;
        let job = Transfer {
            pause: None,
            cancel: &AtomicBool::new(false),
            progress: &|_, _| {},
        };
        job.upload(&s, &src, &dir, file).await?;
        ensure!(list(&s, &dir).await?.iter().any(|e| e.name == file));
        term.close().await?;
        ensure!(job.upload(&s, &src, &dir, file).await.is_err());
        job.download(&s, &remote, &dst).await?;
        ensure!(std::fs::read(&dst)? == data);
        println!("SFTP shared session, collision and 1048583-byte roundtrip passed");
        Ok(())
    }
    .await;
    let _ = s.remove_file(&remote).await;
    let cleanup = s.remove_dir(&dir).await;
    for path in [src, dst] {
        let _ = std::fs::remove_file(path);
    }
    let _ = std::fs::remove_dir(local);
    if cleanup.is_err() {
        println!("Check temporary directory {name}");
    }
    result?;
    cleanup?;
    println!("Remote cleanup confirmed");
    ssh.disconnect().await?;
    Ok(())
}
