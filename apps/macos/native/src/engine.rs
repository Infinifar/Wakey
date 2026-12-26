use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{fs, path::PathBuf};
use wakey_desktop_core::{
    config::{self, Computer, Device, KEY, TOKEN},
    service::{Role, Service},
    startup::Startup,
};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum Request {
    Load {
        directory: PathBuf,
    },
    Agent {
        computer: Computer,
        start: bool,
        simulate: bool,
    },
    Bridge {
        devices: Vec<Device>,
        start: bool,
    },
    Startup,
    SetStartup {
        agent: bool,
        bridge: bool,
        live: bool,
        computer: Option<Computer>,
    },
    ResumeAgent,
    ResumeBridge,
    StopAgent,
    StopBridge,
    Status,
    Key,
    Token,
    Wake {
        device: Device,
    },
    Quit,
}

#[derive(Default)]
pub struct Engine {
    directory: Option<PathBuf>,
    agent: Option<Service>,
    bridge: Option<Service>,
}

fn poll(slot: &mut Option<Service>) -> Value {
    let Some(service) = slot else {
        return json!({});
    };
    if let Err(error) = service.poll() {
        *slot = None;
        return json!({"error":format!("{error:#}")});
    }
    json!({"endpoint":service.endpoint.map(|a| a.to_string()).unwrap_or_default()})
}

impl Engine {
    pub fn handle(&mut self, request: Request) -> Result<Value> {
        if let Request::Load { directory } = request {
            ensure!(
                self.directory.is_none() && directory.is_absolute(),
                "Invalid configuration directory"
            );
            let mut builder = fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder.recursive(true).create(&directory)?;
            let computer = config::computer(&directory);
            let devices = config::devices(&directory);
            let result = json!({
                "agentError":computer.as_ref().err().map(|e| format!("{e:#}")),
                "bridgeError":devices.as_ref().err().map(|e| format!("{e:#}")),
                "computer":computer.unwrap_or_default(),
                "devices":devices.unwrap_or_else(|_|vec![Device::new("desk".into())]),
                "hasKey":directory.join(KEY).is_file(),
                "hasToken":directory.join(TOKEN).is_file(),
            });
            self.directory = Some(directory);
            return Ok(result);
        }
        let dir = self
            .directory
            .as_ref()
            .context("No configuration directory")?;
        match request {
            Request::Load { .. } => unreachable!(),
            Request::Agent {
                computer,
                start,
                simulate,
            } => {
                ensure!(self.agent.is_none(), "Stop the agent before editing");
                config::computer(dir)?; // Never replace an unreadable file with defaults.
                let (settings, key) = config::save_computer(dir, &computer)?;
                // Drop any approval invalidated by a change before the next launch.
                Startup::load(dir)?;
                if start {
                    self.agent = Some(Service::start(Role::Agent(settings, key, simulate))?);
                }
            }
            Request::Bridge { devices, start } => {
                ensure!(self.bridge.is_none(), "Stop the bridge before editing");
                config::devices(dir)?;
                let cfg = config::save_devices(dir, &devices)?;
                if start {
                    self.bridge = Some(Service::start(Role::local_bridge(cfg))?);
                }
            }
            Request::Startup => {
                if dir.join("startup.json").try_exists()? {
                    return Ok(startup_status(&Startup::load(dir)?));
                }
            }
            Request::SetStartup {
                agent,
                bridge,
                live,
                computer,
            } => {
                let mut prefs = Startup::load(dir)?;
                prefs.update(dir, agent, bridge, live, computer.as_ref())?;
                return Ok(startup_status(&prefs));
            }
            Request::ResumeAgent => {
                ensure!(self.agent.is_none(), "Agent already started");
                let role = Startup::load(dir)?.agent_role(dir)?;
                let simulated = matches!(role, Role::Agent(_, _, true));
                self.agent = Some(Service::start(role)?);
                return Ok(json!({"live":!simulated}));
            }
            Request::ResumeBridge => {
                ensure!(self.bridge.is_none(), "Bridge already started");
                self.bridge = Some(Service::start(Role::resume_bridge(dir)?)?);
            }
            Request::StopAgent => self.agent = None,
            Request::StopBridge => self.bridge = None,
            Request::Status => {
                return Ok(json!({
                    "agent":poll(&mut self.agent), "bridge":poll(&mut self.bridge),
                }));
            }
            Request::Key => return Ok(json!({"secret":config::secret(dir, KEY)?})),
            Request::Token => return Ok(json!({"secret":config::secret(dir, TOKEN)?})),
            Request::Wake { device } => device.wake()?,
            Request::Quit => *self = Self::default(),
        }
        Ok(json!({}))
    }
}

fn startup_status(prefs: &Startup) -> Value {
    json!({"resumeAgent":prefs.agent,"resumeBridge":prefs.bridge,"live":prefs.live()})
}
