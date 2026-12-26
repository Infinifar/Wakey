//! Per-user desktop configuration. Each application selects its own directory.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    net::Ipv4Addr,
    path::Path,
};

pub const KEY: &str = "control.key";
pub const TOKEN: &str = "bridge.token";

#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Computer {
    pub id: String,
    pub listen: String,
    pub allow: Vec<String>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Device {
    pub id: String,
    pub mac: String,
    pub destination: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub control: String,
}

pub fn local_network() -> Option<(Ipv4Addr, Ipv4Addr)> {
    if_addrs::get_if_addrs()
        .ok()?
        .into_iter()
        .find_map(|nic| match nic.addr {
            if_addrs::IfAddr::V4(addr) if addr.ip.is_private() => Some((addr.ip, addr.broadcast?)),
            _ => None,
        })
}

impl Default for Computer {
    fn default() -> Self {
        Self {
            id: "desk".into(),
            listen: local_network()
                .map(|(ip, _)| format!("{ip}:8788"))
                .unwrap_or_default(),
            allow: vec!["lock".into()],
        }
    }
}

impl Device {
    pub fn new(id: String) -> Self {
        Self {
            id,
            mac: String::new(),
            destination: local_network()
                .map(|(_, ip)| format!("{ip}:9"))
                .unwrap_or_default(),
            control: String::new(),
        }
    }

    pub fn wake(&self) -> Result<()> {
        let device = wakey_bridge::Config::parse_devices(&serde_json::to_string(&[self])?)?
            .into_values()
            .next()
            .context("No target")?;
        let socket = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
        socket.set_broadcast(true)?;
        socket.send_to(&device.mac.magic_packet(), device.destination)?;
        Ok(())
    }
}

pub(crate) fn read<T: serde::de::DeserializeOwned>(
    dir: &Path,
    name: &str,
    default: impl FnOnce() -> T,
) -> Result<T> {
    match fs::read_to_string(dir.join(name)) {
        Ok(s) => Ok(serde_json::from_str(&s).with_context(|| format!("Invalid {name}"))?),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(default()),
        Err(e) => Err(e).context(name.to_owned()),
    }
}

pub fn computer(dir: &Path) -> Result<Computer> {
    read(dir, "agent.json", Computer::default)
}

pub fn devices(dir: &Path) -> Result<Vec<Device>> {
    let items: Vec<Device> = read(dir, "devices.json", || vec![Device::new("desk".into())])?;
    ensure!(
        !items.is_empty(),
        "devices.json must contain at least one device"
    );
    Ok(items)
}

fn new_file(path: &Path) -> std::io::Result<fs::File> {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.write(true).create_new(true).open(path)
}

pub(crate) fn save(dir: &Path, name: &str, contents: &str) -> Result<()> {
    // Never truncate the last known configuration on a short write.
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let mut file = new_file(&tmp)?;
    let result = (|| {
        writeln!(file, "{contents}")?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, dir.join(name))
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.with_context(|| format!("Saving {name}"))
}

pub fn secret(dir: &Path, name: &str) -> Result<String> {
    let text = fs::read_to_string(dir.join(name)).with_context(|| name.to_owned())?;
    let text = text.trim();
    if name == KEY {
        wakey_control::parse_key(text)?;
    } else {
        ensure!(
            text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit()),
            "Invalid bridge.token"
        );
    }
    Ok(text.to_owned())
}

fn ensure_secret(dir: &Path, name: &str) -> Result<String> {
    let path = dir.join(name);
    if !path.try_exists()? {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("{e}"))?;
        let text: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let mut file = new_file(&path)?;
        writeln!(file, "{text}")?;
        file.sync_all()?;
    }
    secret(dir, name)
}

pub fn save_computer(dir: &Path, data: &Computer) -> Result<(wakey_agent::Settings, [u8; 32])> {
    let json = serde_json::to_string_pretty(data)?;
    let settings = wakey_agent::settings(&json)?;
    let key = wakey_control::parse_key(&ensure_secret(dir, KEY)?)?;
    save(dir, "agent.json", &json)?;
    Ok((settings, key))
}

pub fn save_devices(dir: &Path, data: &[Device]) -> Result<wakey_bridge::Config> {
    let json = serde_json::to_string_pretty(data)?;
    wakey_bridge::Config::parse_devices(&json)?;
    let cfg = wakey_bridge::Config::parse(&json, &ensure_secret(dir, TOKEN)?)?;
    save(dir, "devices.json", &json)?;
    Ok(cfg)
}
