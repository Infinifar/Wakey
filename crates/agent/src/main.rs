//! Explicitly started desktop companion. Only fixed, locally enabled actions.
mod platform;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{
    env, fs,
    net::SocketAddrV4,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{
    net::TcpListener,
    sync::{Mutex, Semaphore},
};
use wakey_control::{Action, Outcome, Session, parse_key, private_endpoint, valid_id};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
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

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let simulate = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [mode] if mode == "--dry-run" => true,
        [mode] if mode == "--enable" => false,
        _ => anyhow::bail!("usage: wakey-agent --dry-run | --enable"),
    };
    let config: Settings =
        serde_json::from_str(&fs::read_to_string("agent.json").context("read agent.json")?)?;
    ensure!(
        valid_id(&config.id) && !config.allow.is_empty(),
        "check id and allowed actions"
    );
    ensure!(
        private_endpoint(config.listen),
        "bind an explicit private IPv4 address and port >= 1024"
    );
    let key = parse_key(
        fs::read_to_string("control.key")
            .context("read control.key")?
            .trim(),
    )?;
    let listener = TcpListener::bind(config.listen).await?;
    eprintln!(
        "Wakey agent {} listening on {} (dry run: {simulate})",
        config.id, config.listen
    );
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
