// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::mem::size_of;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use thiserror::Error;

use crate::policy::PolicyDecision;

pub const ABI_VERSION: u16 = 1;
pub const CMD_GET_VERSION: u32 = 1;
pub const CMD_GET_STATUS: u32 = 2;
pub const CMD_CHECK_UID: u32 = 3;
pub const CMD_GRANT_UID: u32 = 4;
pub const CMD_REVOKE_UID: u32 = 5;
pub const CMD_DENY_UID: u32 = 6;
pub const CMD_HANDSHAKE: u32 = 7;

const XIERUSU_IOC_MAGIC: u32 = 0xE1;
const XIERUSU_IOC_EXCHANGE_NR: u32 = 0x01;
const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;
const IOC_NR_SHIFT: u32 = 0;
const IOC_TYPE_SHIFT: u32 = 8;
const IOC_SIZE_SHIFT: u32 = 16;
const IOC_DIR_SHIFT: u32 = 30;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KernelRequest {
    abi_version: u16,
    struct_size: u16,
    command: u32,
    uid: u32,
    flags: u32,
    nonce: u64,
    client_version: u32,
    reserved: [u32; 9],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KernelResponse {
    abi_version: u16,
    struct_size: u16,
    code: i32,
    status: u32,
    value: u32,
    allow_count: u32,
    deny_count: u32,
    daemon_sessions: u32,
    reserved0: u32,
    nonce: u64,
    version: [u8; 24],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct KernelExchange {
    request: KernelRequest,
    response: KernelResponse,
}

const _: () = assert!(size_of::<KernelRequest>() == 64);
const _: () = assert!(size_of::<KernelResponse>() == 64);
const _: () = assert!(size_of::<KernelExchange>() == 128);

const fn ioctl_exchange_number() -> libc::c_ulong {
    let direction = IOC_READ | IOC_WRITE;
    ((direction << IOC_DIR_SHIFT)
        | (XIERUSU_IOC_MAGIC << IOC_TYPE_SHIFT)
        | (XIERUSU_IOC_EXCHANGE_NR << IOC_NR_SHIFT)
        | ((size_of::<KernelExchange>() as u32) << IOC_SIZE_SHIFT)) as libc::c_ulong
}

#[cfg(target_os = "android")]
const XIERUSU_IOC_EXCHANGE: libc::c_int = ioctl_exchange_number() as libc::c_int;
#[cfg(not(target_os = "android"))]
const XIERUSU_IOC_EXCHANGE: libc::c_ulong = ioctl_exchange_number();
static NONCE_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelStatus {
    pub active: bool,
    pub version: String,
    pub allow_count: u32,
    pub deny_count: u32,
    pub daemon_sessions: u32,
}

#[derive(Debug, Error)]
pub enum KernelError {
    #[error("failed to open kernel device: {0}")]
    Open(#[source] std::io::Error),
    #[error("kernel ioctl failed: {0}")]
    Ioctl(#[source] std::io::Error),
    #[error("kernel rejected command with code {0}")]
    Rejected(i32),
    #[error("kernel ABI mismatch: daemon={daemon}, kernel={kernel}")]
    AbiMismatch { daemon: u16, kernel: u16 },
    #[error("kernel returned a mismatched nonce")]
    NonceMismatch,
    #[error("kernel returned invalid UTF-8 version data")]
    InvalidVersion,
    #[error("daemon has not completed the kernel handshake")]
    NotAuthenticated,
}

pub trait KernelInterface: Send {
    fn version(&mut self) -> Result<String, KernelError>;
    fn status(&mut self) -> Result<KernelStatus, KernelError>;
    fn check_uid(&mut self, uid: u32) -> Result<PolicyDecision, KernelError>;
    fn set_policy(&mut self, uid: u32, decision: PolicyDecision) -> Result<(), KernelError>;
}

pub struct RealKernel {
    file: File,
    authenticated: bool,
}

impl RealKernel {
    pub fn connect(path: &Path) -> Result<Self, KernelError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(KernelError::Open)?;
        let mut kernel = Self {
            file,
            authenticated: false,
        };
        kernel.handshake()?;
        Ok(kernel)
    }

    fn handshake(&mut self) -> Result<(), KernelError> {
        let response = self.exchange(CMD_HANDSHAKE, 0, false)?;
        if response.value != u32::from(ABI_VERSION) {
            return Err(KernelError::AbiMismatch {
                daemon: ABI_VERSION,
                kernel: response.value as u16,
            });
        }
        self.authenticated = true;
        Ok(())
    }

    #[allow(unsafe_code)]
    fn exchange(
        &mut self,
        command: u32,
        uid: u32,
        require_handshake: bool,
    ) -> Result<KernelResponse, KernelError> {
        if require_handshake && !self.authenticated {
            return Err(KernelError::NotAuthenticated);
        }

        let nonce = next_nonce();
        let mut exchange = KernelExchange {
            request: KernelRequest {
                abi_version: ABI_VERSION,
                struct_size: size_of::<KernelRequest>() as u16,
                command,
                uid,
                flags: 0,
                nonce,
                client_version: pack_version(0, 1, 0),
                reserved: [0; 9],
            },
            response: KernelResponse::default(),
        };

        // SAFETY: `exchange` is a fully initialized `#[repr(C)]` value matching
        // the shared 128-byte UAPI structure. The owned file descriptor remains
        // valid for the entire call. The kernel validates the ioctl size and ABI.
        let result = unsafe {
            libc::ioctl(
                self.file.as_raw_fd(),
                XIERUSU_IOC_EXCHANGE,
                std::ptr::addr_of_mut!(exchange),
            )
        };
        if result < 0 {
            return Err(KernelError::Ioctl(std::io::Error::last_os_error()));
        }

        let response = exchange.response;
        if response.abi_version != ABI_VERSION {
            return Err(KernelError::AbiMismatch {
                daemon: ABI_VERSION,
                kernel: response.abi_version,
            });
        }
        if response.nonce != nonce {
            return Err(KernelError::NonceMismatch);
        }
        if response.code != 0 {
            return Err(KernelError::Rejected(response.code));
        }
        Ok(response)
    }
}

impl KernelInterface for RealKernel {
    fn version(&mut self) -> Result<String, KernelError> {
        let response = self.exchange(CMD_GET_VERSION, 0, true)?;
        decode_version(&response.version)
    }

    fn status(&mut self) -> Result<KernelStatus, KernelError> {
        let response = self.exchange(CMD_GET_STATUS, 0, true)?;
        Ok(KernelStatus {
            active: response.status == 1,
            version: decode_version(&response.version)?,
            allow_count: response.allow_count,
            deny_count: response.deny_count,
            daemon_sessions: response.daemon_sessions,
        })
    }

    fn check_uid(&mut self, uid: u32) -> Result<PolicyDecision, KernelError> {
        let response = self.exchange(CMD_CHECK_UID, uid, true)?;
        match response.value {
            1 => Ok(PolicyDecision::Allow),
            2 => Ok(PolicyDecision::Deny),
            _ => Ok(PolicyDecision::Ask),
        }
    }

    fn set_policy(&mut self, uid: u32, decision: PolicyDecision) -> Result<(), KernelError> {
        let command = match decision {
            PolicyDecision::Allow => CMD_GRANT_UID,
            PolicyDecision::Deny => CMD_DENY_UID,
            PolicyDecision::Ask => CMD_REVOKE_UID,
        };
        self.exchange(command, uid, true)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct MockKernel {
    version: String,
    policies: BTreeMap<u32, PolicyDecision>,
}

impl Default for MockKernel {
    fn default() -> Self {
        Self {
            version: "0.1.0-mock".to_owned(),
            policies: BTreeMap::new(),
        }
    }
}

impl KernelInterface for MockKernel {
    fn version(&mut self) -> Result<String, KernelError> {
        Ok(self.version.clone())
    }

    fn status(&mut self) -> Result<KernelStatus, KernelError> {
        let allow_count = self
            .policies
            .values()
            .filter(|decision| **decision == PolicyDecision::Allow)
            .count() as u32;
        let deny_count = self
            .policies
            .values()
            .filter(|decision| **decision == PolicyDecision::Deny)
            .count() as u32;
        Ok(KernelStatus {
            active: true,
            version: self.version.clone(),
            allow_count,
            deny_count,
            daemon_sessions: 1,
        })
    }

    fn check_uid(&mut self, uid: u32) -> Result<PolicyDecision, KernelError> {
        Ok(self
            .policies
            .get(&uid)
            .copied()
            .unwrap_or(PolicyDecision::Ask))
    }

    fn set_policy(&mut self, uid: u32, decision: PolicyDecision) -> Result<(), KernelError> {
        if decision == PolicyDecision::Ask {
            self.policies.remove(&uid);
        } else {
            self.policies.insert(uid, decision);
        }
        Ok(())
    }
}

fn decode_version(bytes: &[u8; 24]) -> Result<String, KernelError> {
    let length = bytes
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(bytes.len());
    std::str::from_utf8(&bytes[..length])
        .map(str::to_owned)
        .map_err(|_| KernelError::InvalidVersion)
}

fn next_nonce() -> u64 {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos() as u64);
    time ^ NONCE_COUNTER.fetch_add(1, Ordering::Relaxed) ^ u64::from(std::process::id())
}

const fn pack_version(major: u32, minor: u32, patch: u32) -> u32 {
    (major << 24) | (minor << 16) | patch
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_abi_is_exactly_128_bytes() {
        assert_eq!(size_of::<KernelExchange>(), 128);
    }

    #[test]
    fn mock_kernel_tracks_policy() -> Result<(), KernelError> {
        let mut kernel = MockKernel::default();
        kernel.set_policy(10_234, PolicyDecision::Allow)?;
        assert_eq!(kernel.check_uid(10_234)?, PolicyDecision::Allow);
        kernel.set_policy(10_234, PolicyDecision::Ask)?;
        assert_eq!(kernel.check_uid(10_234)?, PolicyDecision::Ask);
        Ok(())
    }
}
