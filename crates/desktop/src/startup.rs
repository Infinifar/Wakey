//! User-selected services, separate from the OS login registration.
//! Live permission applies only to a confirmed, saved agent and pairing key.
use crate::{
    config::{self, Computer, KEY},
    service::Role,
};
use anyhow::{Result, ensure};
use blake2::{Blake2s256, Digest};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

const FILE: &str = "startup.json";

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Startup {
    pub agent: bool,
    pub bridge: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    approval: Option<[u8; 32]>,
}

struct Saved {
    json: String,
    key: [u8; 32],
}

impl Saved {
    fn load(dir: &Path) -> Result<Self> {
        let json = fs::read_to_string(dir.join("agent.json"))?;
        let key = wakey_control::parse_key(&config::secret(dir, KEY)?)?;
        Ok(Self { json, key })
    }
    fn stamp(&self) -> [u8; 32] {
        Blake2s256::new()
            .chain_update(self.key)
            .chain_update(self.json.as_bytes())
            .finalize()
            .into()
    }
}

impl Startup {
    pub fn load(dir: &Path) -> Result<Self> {
        let mut prefs: Self = config::read(dir, FILE, Self::default)?;
        if let Some(stamp) = prefs.approval
            && !(prefs.agent && Saved::load(dir).is_ok_and(|s| s.stamp() == stamp))
        {
            prefs.approval = None;
            prefs.save(dir)?;
        }
        Ok(prefs)
    }

    pub fn live(&self) -> bool {
        self.agent && self.approval.is_some()
    }

    pub fn agent_role(&self, dir: &Path) -> Result<Role> {
        let saved = Saved::load(dir)?;
        let simulate = !self.agent || self.approval != Some(saved.stamp());
        Ok(Role::Agent(
            wakey_agent::settings(&saved.json)?,
            saved.key,
            simulate,
        ))
    }

    fn save(&self, dir: &Path) -> Result<()> {
        config::save(dir, FILE, &serde_json::to_string_pretty(self)?)
    }

    /// Supply a computer only on explicit confirmation, never on a generic save.
    pub fn update(
        &mut self,
        dir: &Path,
        agent: bool,
        bridge: bool,
        live: bool,
        confirm: Option<&Computer>,
    ) -> Result<()> {
        let approval = if agent && live {
            let saved = Saved::load(dir)?;
            let stamp = saved.stamp();
            if let Some(pc) = confirm {
                ensure!(
                    serde_json::from_str::<Computer>(&saved.json)? == *pc,
                    "Save the agent settings first"
                );
                wakey_agent::settings(&saved.json)?;
            } else {
                ensure!(
                    self.approval == Some(stamp),
                    "Confirm the saved permissions first"
                );
            }
            Some(stamp)
        } else {
            None
        };
        if agent && !self.agent {
            Role::resume_agent(dir)?;
        }
        if bridge && !self.bridge {
            Role::resume_bridge(dir)?;
        }
        let next = Self {
            agent,
            bridge,
            approval,
        };
        next.save(dir)?;
        *self = next;
        Ok(())
    }
}
