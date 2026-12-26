//! Shared desktop service. Only fixed, locally enabled actions.
mod platform;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{
    net::{SocketAddr, SocketAddrV4},
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{
    net::TcpListener,
    sync::{Mutex, Semaphore},
};
use wakey_control::{Action, Outcome, Session, private_endpoint, valid_id};

/// Bind a local opt-in to the exact settings and pairing key read at launch.
pub fn approval_stamp(key: &[u8; 32], json: &str) -> [u8; 32] {
    use blake2::{Blake2s256, Digest};
    Blake2s256::new()
        .chain_update(key)
        .chain_update(json.as_bytes())
        .finalize()
        .into()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    id: String,
    listen: SocketAddrV4,
    allow: Vec<Action>,
}

struct Agent {
    config: Settings,
    key: [u8; 32],
    simulate: bool,
    last: Mutex<Option<Instant>>,
}

impl Agent {
    async fn perform(&self, action: Action) -> Outcome {
        if !self.config.allow.contains(&action) {
            return Outcome::Disabled;
        }
        let Ok(mut last) = self.last.try_lock() else {
            return Outcome::Busy;
        };
        if last.is_some_and(|t| t.elapsed() < Duration::from_secs(10)) {
            return Outcome::Busy;
        }
        *last = Some(Instant::now());
        if self.simulate {
            eprintln!("DRY RUN: {action:?}");
            return Outcome::Simulated;
        }
        eprintln!("Requesting {action:?} from the operating system");
        match tokio::task::spawn_blocking(move || platform::execute(action)).await {
            Ok(Ok(true)) => Outcome::Accepted,
            _ => Outcome::Failed,
        }
    }
}

pub fn settings(json: &str) -> Result<Settings> {
    let config: Settings = serde_json::from_str(json)?;
    ensure!(
        valid_id(&config.id) && !config.allow.is_empty(),
        "check id and allowed actions"
    );
    ensure!(
        private_endpoint(config.listen),
        "bind an explicit private IPv4 address and port >= 1024"
    );
    Ok(config)
}

/// Signal readiness only once the OS has accepted the configured bind address.
pub async fn serve(
    config: Settings,
    key: [u8; 32],
    simulate: bool,
    ready: impl FnOnce(SocketAddr),
) -> Result<()> {
    let listener = TcpListener::bind(config.listen)
        .await
        .context("cannot bind agent listener")?;
    eprintln!(
        "Wakey agent {} listening on {} (dry run: {simulate})",
        config.id, config.listen
    );
    ready(listener.local_addr()?);
    let state = Arc::new(Agent {
        config,
        key,
        simulate,
        last: Mutex::new(None),
    });
    let capacity = Arc::new(Semaphore::new(8));
    loop {
        let permit = capacity.clone().acquire_owned().await?;
        let (socket, _) = listener.accept().await?;
        let agent = state.clone();
        tokio::spawn(async move {
            let _permit = permit;
            if let Ok((session, action)) =
                Session::receive(socket, &agent.config.id, &agent.key).await
            {
                let outcome = agent.perform(action).await;
                let _ = session.respond(outcome).await;
            }
        });
    }
}
