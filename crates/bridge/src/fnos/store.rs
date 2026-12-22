use crate::{Config, Shared, config::Entry};
use anyhow::{Context, Result, ensure};
use axum::extract::FromRef;
use serde_json::{Value, json};
use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    os::unix::fs::OpenOptionsExt,
    path::PathBuf,
    sync::{Arc, RwLock},
};

#[derive(Clone)]
pub(super) struct Manager(pub Arc<RwLock<Store>>);

impl FromRef<Manager> for Shared {
    fn from_ref(state: &Manager) -> Shared {
        state.0.read().unwrap().config.clone()
    }
}

pub(super) struct Store {
    dir: PathBuf,
    entries: Vec<Entry>,
    pub config: Shared,
    pub revision: String,
}

fn random_hex() -> Result<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| anyhow::anyhow!("cannot generate random bytes"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

impl Store {
    pub fn load(dir: PathBuf) -> Result<Manager> {
        let entries: Vec<Entry> = match fs::read(dir.join("devices.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes).context("invalid devices.json")?,
            Err(e) if e.kind() == ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e.into()),
        };
        let (token, new) = match fs::read_to_string(dir.join("bridge.token")) {
            Ok(text) => (text, false),
            Err(e) if e.kind() == ErrorKind::NotFound => (random_hex()?, true),
            Err(e) => return Err(e.into()),
        };
        let config = Arc::new(Config::from_entries(&entries, &token)?);
        let store = Self {
            dir,
            entries,
            config,
            revision: random_hex()?,
        };
        if new {
            store.write("bridge.token", token.as_bytes())?;
        }
        Ok(Manager(Arc::new(RwLock::new(store))))
    }

    // Write a private file next to the destination and only swap a complete copy into place.
    fn write(&self, name: &str, data: &[u8]) -> Result<()> {
        let temp = self.dir.join(format!(".{name}.{}", random_hex()?));
        let mut file = OpenOptions::new()
            .mode(0o600)
            .create_new(true)
            .write(true)
            .open(&temp)?;
        let result = (|| {
            file.write_all(data)?;
            file.write_all(b"\n")?;
            file.sync_all()?;
            fs::rename(&temp, self.dir.join(name))
        })();
        if result.is_err() {
            let _ = fs::remove_file(temp);
        }
        result.context("cannot save application settings")
    }

    pub fn state(&self) -> Value {
        json!({"devices":self.entries, "revision":self.revision})
    }

    pub fn token(&self) -> &str {
        self.config.authorization.strip_prefix("Bearer ").unwrap()
    }

    pub fn save(&mut self, entries: Vec<Entry>) -> Result<()> {
        let config = Config::from_entries(&entries, self.token())?;
        let data = serde_json::to_vec_pretty(&entries)?;
        ensure!(data.len() <= 512 * 1024, "device list too large");
        let revision = random_hex()?;
        self.write("devices.json", &data)?;
        self.entries = entries;
        self.config = Arc::new(config);
        self.revision = revision;
        Ok(())
    }

    pub fn rotate(&mut self) -> Result<()> {
        let token = random_hex()?;
        let config = Config::from_entries(&self.entries, &token)?;
        let revision = random_hex()?;
        self.write("bridge.token", token.as_bytes())?;
        self.config = Arc::new(config);
        self.revision = revision;
        Ok(())
    }
}
