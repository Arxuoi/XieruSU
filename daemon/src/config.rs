// SPDX-License-Identifier: Apache-2.0

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

pub const DEFAULT_CONFIG_PATH: &str = "/data/adb/xierusu/config.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct DaemonConfig {
    pub socket_path: PathBuf,
    pub kernel_device: PathBuf,
    pub policy_path: PathBuf,
    pub audit_log_path: PathBuf,
    pub manager_token_path: PathBuf,
    pub manager_uid: Option<u32>,
    pub allow_root_cli: bool,
    pub max_requests_per_minute: u32,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            socket_path: PathBuf::from("/dev/socket/xierusu"),
            kernel_device: PathBuf::from("/dev/xierusu"),
            policy_path: PathBuf::from("/data/adb/xierusu/policy.json"),
            audit_log_path: PathBuf::from("/data/adb/xierusu/audit.jsonl"),
            manager_token_path: PathBuf::from(
                "/data/user/0/dev.xierusu.manager/files/ipc-token",
            ),
            manager_uid: None,
            allow_root_cli: true,
            max_requests_per_minute: 120,
        }
    }
}

impl DaemonConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = fs::read(path)
            .with_context(|| format!("failed to read daemon config {}", path.display()))?;
        let config: Self = serde_json::from_slice(&bytes)
            .with_context(|| format!("invalid daemon config {}", path.display()))?;
        config.validate()?;
        Ok(config)
    }

    pub fn load_or_create(path: &Path) -> Result<Self> {
        if path.exists() {
            return Self::load(path);
        }

        let config = Self::default();
        config.validate()?;
        write_private_json(path, &config)?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        validate_absolute(&self.socket_path, "socket_path")?;
        validate_absolute(&self.kernel_device, "kernel_device")?;
        validate_absolute(&self.policy_path, "policy_path")?;
        validate_absolute(&self.audit_log_path, "audit_log_path")?;
        validate_absolute(&self.manager_token_path, "manager_token_path")?;

        if self.socket_path.as_os_str().as_encoded_bytes().len() >= 104 {
            bail!("socket_path is too long for an Android/Linux Unix-domain socket");
        }
        if let Some(uid) = self.manager_uid {
            validate_managed_uid(uid).context("invalid manager_uid")?;
        }
        if !(10..=10_000).contains(&self.max_requests_per_minute) {
            bail!("max_requests_per_minute must be between 10 and 10000");
        }
        Ok(())
    }
}

pub fn validate_managed_uid(uid: u32) -> Result<()> {
    if !(1_000..=999_999).contains(&uid) {
        bail!("UID {uid} is outside the supported Android UID range 1000..999999");
    }
    Ok(())
}

pub fn write_private_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let parent = path
        .parent()
        .with_context(|| format!("path has no parent: {}", path.display()))?;
    let parent_existed = parent.exists();
    fs::create_dir_all(parent)
        .with_context(|| format!("failed to create {}", parent.display()))?;
    if !parent_existed {
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700))
            .with_context(|| format!("failed to secure {}", parent.display()))?;
    }

    let temp_path = path.with_extension("tmp");
    let bytes = serde_json::to_vec_pretty(value).context("failed to serialize JSON")?;
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .mode(0o600)
        .open(&temp_path)
        .with_context(|| format!("failed to open {}", temp_path.display()))?;
    file.write_all(&bytes)
        .with_context(|| format!("failed to write {}", temp_path.display()))?;
    file.write_all(b"\n")
        .with_context(|| format!("failed to finish {}", temp_path.display()))?;
    file.sync_all()
        .with_context(|| format!("failed to sync {}", temp_path.display()))?;
    drop(file);

    fs::rename(&temp_path, path).with_context(|| {
        format!(
            "failed to atomically replace {} with {}",
            path.display(),
            temp_path.display()
        )
    })?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .with_context(|| format!("failed to secure {}", path.display()))?;
    Ok(())
}

fn validate_absolute(path: &Path, field: &str) -> Result<()> {
    if !path.is_absolute() {
        bail!("{field} must be an absolute path");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_root_as_managed_uid() {
        assert!(validate_managed_uid(0).is_err());
    }

    #[test]
    fn accepts_android_application_uid() {
        assert!(validate_managed_uid(10_234).is_ok());
    }

    #[test]
    fn rejects_relative_paths() {
        let config = DaemonConfig {
            socket_path: PathBuf::from("relative.sock"),
            ..DaemonConfig::default()
        };
        assert!(config.validate().is_err());
    }
}
