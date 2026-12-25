//! Each role owns a runtime so stopping it also drops its accepted connections.
use anyhow::Result;
use std::{
    net::SocketAddr,
    sync::mpsc::{self, Receiver},
    thread::{self, JoinHandle},
};
use tokio::sync::oneshot;

pub enum Role {
    Agent(wakey_agent::Settings, [u8; 32], bool),
    Bridge(wakey_bridge::Config, SocketAddr),
}

impl Role {
    pub fn local_bridge(config: wakey_bridge::Config) -> Self {
        Self::Bridge(config, ([127, 0, 0, 1], 8787).into())
    }

    /// Only resume a complete, existing configuration. Never fill in missing
    /// files, generate credentials or resume a previous live authorization.
    pub fn resume_agent(dir: &std::path::Path) -> Result<Self> {
        let json = std::fs::read_to_string(dir.join("agent.json"))?;
        let key = crate::config::secret(dir, crate::config::KEY)?;
        Ok(Self::Agent(
            wakey_agent::settings(&json)?,
            wakey_control::parse_key(&key)?,
            true,
        ))
    }

    pub fn resume_bridge(dir: &std::path::Path) -> Result<Self> {
        let json = std::fs::read_to_string(dir.join("devices.json"))?;
        let token = crate::config::secret(dir, crate::config::TOKEN)?;
        Ok(Self::local_bridge(wakey_bridge::Config::parse(
            &json, &token,
        )?))
    }
}

pub struct Service {
    pub endpoint: Option<SocketAddr>,
    ready: Receiver<SocketAddr>,
    cancel: Option<oneshot::Sender<()>>,
    worker: Option<JoinHandle<Result<()>>>,
}

impl Service {
    pub fn start(role: Role) -> Result<Self> {
        let (tx, ready) = mpsc::channel();
        let (cancel, stop) = oneshot::channel();
        let worker = thread::Builder::new().spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            let bound = |addr| {
                let _ = tx.send(addr);
            };
            runtime.block_on(async move {
                let serve = async move {
                    match role {
                        Role::Agent(settings, key, simulate) => {
                            wakey_agent::serve(settings, key, simulate, bound).await
                        }
                        Role::Bridge(cfg, addr) => wakey_bridge::serve(cfg, addr, bound).await,
                    }
                };
                tokio::select! {
                    biased;
                    _ = stop => Ok(()),
                    result = serve => result,
                }
            })
        })?;
        Ok(Self {
            endpoint: None,
            ready,
            cancel: Some(cancel),
            worker: Some(worker),
        })
    }

    pub fn poll(&mut self) -> Result<()> {
        if let Ok(addr) = self.ready.try_recv() {
            self.endpoint = Some(addr);
        }
        if self.worker.as_ref().is_some_and(JoinHandle::is_finished) {
            self.worker
                .take()
                .unwrap()
                .join()
                .map_err(|_| anyhow::anyhow!("Service crashed"))??;
            anyhow::bail!("Service exited");
        }
        Ok(())
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        if let Some(cancel) = self.cancel.take() {
            let _ = cancel.send(());
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
