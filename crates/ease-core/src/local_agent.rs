//! Only the identity selected in the local profile may be offered to a server.
//! Neither private key material nor an agent socket crosses the desktop bridge.
use super::Verify;
use anyhow::{ensure, Context, Result};
use russh::{
    client,
    keys::{
        agent::{client::AgentClient, AgentIdentity},
        HashAlg,
    },
};
use tokio::io::{AsyncRead, AsyncWrite};

#[cfg(windows)]
type Transport = tokio::net::windows::named_pipe::NamedPipeClient;
#[cfg(unix)]
type Transport = tokio::net::UnixStream;

async fn connect() -> Result<AgentClient<Transport>> {
    #[cfg(windows)]
    let agent = AgentClient::connect_named_pipe(r"\\.\pipe\openssh-ssh-agent").await;
    #[cfg(unix)]
    let agent = AgentClient::connect_env().await;
    agent.context("SSH Agent 不可用，请检查服务是否已启动")
}
fn identities_for(keys: &[AgentIdentity]) -> Vec<(String, String)> {
    keys.iter()
        .filter_map(|identity| {
            let AgentIdentity::PublicKey { key, comment } = identity else {
                return None;
            };
            let label: String = comment
                .chars()
                .filter(|c| !c.is_control())
                .take(80)
                .collect();
            Some((
                key.fingerprint(HashAlg::Sha256).to_string(),
                format!("{} · {}", key.algorithm(), label),
            ))
        })
        .enumerate()
        .map(|(i, (id, label))| (id, format!("{}  {}", i + 1, label.trim_end_matches(" · "))))
        .collect()
}
pub async fn identities() -> Result<Vec<(String, String)>> {
    let keys = connect()
        .await?
        .request_identities()
        .await
        .context("无法读取 SSH Agent 密钥")?;
    let options = identities_for(&keys);
    ensure!(!options.is_empty(), "SSH Agent 中没有可用的密钥");
    Ok(options)
}
pub(super) async fn login(ssh: &mut client::Handle<Verify>, user: &str, id: &str) -> Result<()> {
    authenticate(ssh, user, id, &mut connect().await?).await
}
async fn authenticate<T: AsyncRead + AsyncWrite + Unpin + Send>(
    ssh: &mut client::Handle<Verify>,
    user: &str,
    id: &str,
    agent: &mut AgentClient<T>,
) -> Result<()> {
    if let Some(binding) = ssh.agent_session_binding() {
        // Older agents may not implement session-bind; do not forward the socket.
        if let Err(e) = agent.bind_session(binding, false).await {
            if !matches!(e, russh::keys::Error::AgentFailure) {
                return Err(e.into());
            }
        }
    }
    let selected = agent
        .request_identities()
        .await
        .context("无法读取 SSH Agent 密钥")?
        .into_iter()
        .find_map(|item| match item {
            AgentIdentity::PublicKey { key, .. }
                if key.fingerprint(HashAlg::Sha256).to_string() == id =>
            {
                Some(key)
            }
            _ => None,
        })
        .context("已选密钥不可用，请重新选择")?;
    let hash = ssh.best_supported_rsa_hash().await?.flatten();
    let auth = ssh
        .authenticate_publickey_with(user, selected, hash, agent)
        .await
        .context("SSH Agent 签名失败")?;
    ensure!(auth.success(), "认证未通过");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use russh::keys::{agent::server::serve, load_secret_key};
    use std::{env, path::PathBuf, sync::Arc};
    #[tokio::test]
    #[ignore = "use the isolated SSH server from tests/loopback.py"]
    async fn selected_identity_authenticates() -> Result<()> {
        let (socket, peer) = tokio::io::duplex(128 * 1024);
        serve(futures_util::stream::iter([Ok(peer)]), ()).await?;
        let mut agent = AgentClient::connect(socket);
        let key = load_secret_key(
            PathBuf::from(env::var("EASE_KEY")?),
            Some(&env::var("EASE_PASSWORD")?),
        )?;
        agent.add_identity(&key, &[]).await?;
        let options = identities_for(&agent.request_identities().await?);
        assert_eq!(options.len(), 1);
        let verify = Verify {
            pin: Some(env::var("EASE_FP")?),
            observed: Arc::default(),
        };
        let mut ssh = client::connect(
            Arc::default(),
            ("127.0.0.1", env::var("EASE_PORT")?.parse::<u16>()?),
            verify,
        )
        .await?;
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            assert!(authenticate(&mut ssh, "demo", "not-selected", &mut agent)
                .await
                .is_err());
            authenticate(&mut ssh, "demo", &options[0].0, &mut agent).await
        })
        .await??;
        let session = crate::Session(ssh, std::env::var("EASE_FP")?);
        let s = session.sftp().await?;
        assert!(s.metadata("/welcome.txt").await?.is_regular());
        Ok(())
    }
}
