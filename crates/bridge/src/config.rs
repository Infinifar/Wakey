use std::{collections::BTreeMap, net::SocketAddrV4, time::Instant};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use wakey_wol::Mac;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    id: String,
    mac: String,
    destination: SocketAddrV4,
    #[serde(skip_serializing_if = "Option::is_none")]
    control: Option<SocketAddrV4>,
}

pub struct Device {
    pub mac: Mac,
    pub destination: SocketAddrV4,
    pub control: Option<SocketAddrV4>,
    pub last_control: Mutex<Option<Instant>>,
    pub last_sent: Mutex<Option<Instant>>,
}

pub struct Config {
    pub devices: BTreeMap<String, Device>,
    pub authorization: String,
}

impl Config {
    pub fn parse(devices: &str, token: &str) -> Result<Self> {
        let entries = Self::read_devices(devices)?;
        Self::from_entries(&entries, token)
    }

    pub(super) fn from_entries(entries: &[Entry], token: &str) -> Result<Self> {
        let token = token.trim();
        ensure!(
            token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit()),
            "token file must contain 64 hex digits"
        );
        Ok(Self {
            devices: Self::validate(entries)?,
            authorization: format!("Bearer {token}"),
        })
    }

    pub fn parse_devices(devices: &str) -> Result<BTreeMap<String, Device>> {
        Self::validate(&Self::read_devices(devices)?)
    }

    fn read_devices(devices: &str) -> Result<Vec<Entry>> {
        let entries: Vec<Entry> = serde_json::from_str(devices).context("invalid device list")?;
        ensure!(!entries.is_empty(), "configure at least one device");
        Ok(entries)
    }

    fn validate(entries: &[Entry]) -> Result<BTreeMap<String, Device>> {
        let mut devices = BTreeMap::new();
        for entry in entries {
            let id = entry.id.clone();
            ensure!(
                wakey_control::valid_id(&id),
                "invalid device id (use 1–48 ASCII letters, digits, '-' or '_')"
            );
            ensure!(!devices.contains_key(&id), "duplicate device id {id}");
            let mac = entry
                .mac
                .parse()
                .with_context(|| format!("invalid MAC for {id}"))?;
            let destination = entry.destination;
            ensure!(
                destination.port() > 0
                    && !destination.ip().is_unspecified()
                    && !destination.ip().is_multicast(),
                "invalid IPv4 destination for {id}"
            );
            if let Some(addr) = entry.control {
                ensure!(
                    wakey_control::private_endpoint(addr),
                    "invalid private control address for {id}"
                );
            }
            devices.insert(
                id,
                Device {
                    mac,
                    destination,
                    control: entry.control,
                    last_control: Mutex::new(None),
                    last_sent: Mutex::new(None),
                },
            );
        }
        Ok(devices)
    }
}
