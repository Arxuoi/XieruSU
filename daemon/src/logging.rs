// SPDX-License-Identifier: Apache-2.0

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing_subscriber::EnvFilter;

const MAX_AUDIT_READ_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuditEvent {
    pub timestamp_unix: u64,
    pub actor_uid: u32,
    pub command: String,
    pub target_uid: Option<u32>,
    pub success: bool,
    pub code: i32,
    pub message: String,
}

impl AuditEvent {
    pub fn new(
        actor_uid: u32,
        command: impl Into<String>,
        target_uid: Option<u32>,
        success: bool,
        code: i32,
        message: impl Into<String>,
    ) -> Self {
        Self {
            timestamp_unix: now_unix(),
            actor_uid,
            command: command.into(),
            target_uid,
            success,
            code,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AuditLogger {
    path: Arc<PathBuf>,
    lock: Arc<Mutex<()>>,
}

impl AuditLogger {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: Arc::new(path.into()),
            lock: Arc::new(Mutex::new(())),
        }
    }

    pub fn record(&self, event: &AuditEvent) -> Result<()> {
        let _guard = self
            .lock
            .lock()
            .map_err(|_| anyhow::anyhow!("audit log lock was poisoned"))?;
        ensure_parent(&self.path)?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(self.path.as_ref())
            .with_context(|| format!("failed to open audit log {}", self.path.display()))?;
        file.set_permissions(fs::Permissions::from_mode(0o600))
            .context("failed to secure audit log permissions")?;
        serde_json::to_writer(&mut file, event).context("failed to serialize audit event")?;
        file.write_all(b"\n")
            .context("failed to append audit event")?;
        file.sync_data().context("failed to sync audit event")?;
        Ok(())
    }

    pub fn read_tail(&self, limit: usize) -> Result<Vec<Value>> {
        let _guard = self
            .lock
            .lock()
            .map_err(|_| anyhow::anyhow!("audit log lock was poisoned"))?;
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let mut file = File::open(self.path.as_ref())
            .with_context(|| format!("failed to open audit log {}", self.path.display()))?;
        let length = file.metadata().context("failed to stat audit log")?.len();
        if length > MAX_AUDIT_READ_BYTES {
            file.seek(SeekFrom::Start(length - MAX_AUDIT_READ_BYTES))
                .context("failed to seek audit log")?;
        }
        let mut text = String::new();
        file.read_to_string(&mut text)
            .context("failed to read audit log")?;
        let mut events: Vec<Value> = text
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect();
        if events.len() > limit {
            events.drain(..events.len() - limit);
        }
        Ok(events)
    }

    pub fn clear(&self) -> Result<()> {
        let _guard = self
            .lock
            .lock()
            .map_err(|_| anyhow::anyhow!("audit log lock was poisoned"))?;
        ensure_parent(&self.path)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .mode(0o600)
            .open(self.path.as_ref())
            .with_context(|| format!("failed to clear audit log {}", self.path.display()))?;
        file.set_permissions(fs::Permissions::from_mode(0o600))
            .context("failed to secure audit log permissions")?;
        Ok(())
    }

    pub fn path(&self) -> &Path {
        self.path.as_ref()
    }
}

pub fn init() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .try_init();
}

fn ensure_parent(path: &Path) -> Result<()> {
    let parent = path
        .parent()
        .with_context(|| format!("path has no parent: {}", path.display()))?;
    fs::create_dir_all(parent).with_context(|| format!("failed to create {}", parent.display()))?;
    Ok(())
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}
