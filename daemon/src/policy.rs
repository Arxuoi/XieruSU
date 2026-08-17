// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::config::{validate_managed_uid, write_private_json};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PolicyDecision {
    Ask,
    Allow,
    Deny,
}

impl PolicyDecision {
    pub const fn kernel_value(self) -> u32 {
        match self {
            Self::Ask => 0,
            Self::Allow => 1,
            Self::Deny => 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyRecord {
    pub uid: u32,
    pub decision: PolicyDecision,
    pub updated_at_unix: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct PolicyFile {
    #[serde(default)]
    records: Vec<PolicyRecord>,
}

#[derive(Debug)]
pub struct PolicyStore {
    path: PathBuf,
    records: BTreeMap<u32, PolicyRecord>,
}

impl PolicyStore {
    pub fn load(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        if !path.exists() {
            return Ok(Self {
                path,
                records: BTreeMap::new(),
            });
        }

        let bytes = fs::read(&path)
            .with_context(|| format!("failed to read policy file {}", path.display()))?;
        let file: PolicyFile = serde_json::from_slice(&bytes)
            .with_context(|| format!("invalid policy file {}", path.display()))?;
        let mut records = BTreeMap::new();
        for record in file.records {
            validate_managed_uid(record.uid)?;
            if record.decision != PolicyDecision::Ask {
                records.insert(record.uid, record);
            }
        }
        Ok(Self { path, records })
    }

    pub fn set(&mut self, uid: u32, decision: PolicyDecision) -> Result<Option<PolicyRecord>> {
        validate_managed_uid(uid)?;
        if decision == PolicyDecision::Ask {
            return Ok(self.records.remove(&uid));
        }

        let record = PolicyRecord {
            uid,
            decision,
            updated_at_unix: now_unix(),
        };
        Ok(self.records.insert(uid, record))
    }

    pub fn restore(&mut self, uid: u32, previous: Option<PolicyRecord>) {
        if let Some(record) = previous {
            self.records.insert(uid, record);
        } else {
            self.records.remove(&uid);
        }
    }

    pub fn get(&self, uid: u32) -> PolicyDecision {
        self.records
            .get(&uid)
            .map_or(PolicyDecision::Ask, |record| record.decision)
    }

    pub fn list(&self) -> Vec<PolicyRecord> {
        self.records.values().cloned().collect()
    }

    pub fn persist(&self) -> Result<()> {
        let file = PolicyFile {
            records: self.list(),
        };
        write_private_json(&self.path, &file)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "xierusu-{name}-{}-{}.json",
            std::process::id(),
            now_unix()
        ))
    }

    #[test]
    fn allow_deny_and_revoke_are_deterministic() -> Result<()> {
        let path = test_path("policy-state");
        let mut store = PolicyStore::load(path)?;
        store.set(10_234, PolicyDecision::Allow)?;
        assert_eq!(store.get(10_234), PolicyDecision::Allow);
        store.set(10_234, PolicyDecision::Deny)?;
        assert_eq!(store.get(10_234), PolicyDecision::Deny);
        store.set(10_234, PolicyDecision::Ask)?;
        assert_eq!(store.get(10_234), PolicyDecision::Ask);
        Ok(())
    }

    #[test]
    fn policy_round_trips_through_private_json() -> Result<()> {
        let path = test_path("policy-roundtrip");
        let mut store = PolicyStore::load(path.clone())?;
        store.set(10_234, PolicyDecision::Allow)?;
        store.persist()?;

        let loaded = PolicyStore::load(path.clone())?;
        assert_eq!(loaded.get(10_234), PolicyDecision::Allow);
        let _ = fs::remove_file(path);
        Ok(())
    }
}

