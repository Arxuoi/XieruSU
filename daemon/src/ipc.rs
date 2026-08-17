// SPDX-License-Identifier: Apache-2.0

use std::collections::{HashMap, VecDeque};
use std::ffi::CString;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};

use crate::commands::{AppState, dispatch};
use crate::config::DaemonConfig;
use crate::protocol::{
    IPC_VERSION, IpcRequest, IpcResponse, MAX_REQUEST_BYTES, ProtocolError, code, parse_request,
};

const CONNECTION_TIMEOUT: Duration = Duration::from_secs(5);
static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Default)]
struct RateLimiter {
    requests: HashMap<u32, VecDeque<Instant>>,
}

impl RateLimiter {
    fn allow(&mut self, uid: u32, maximum: u32) -> bool {
        let now = Instant::now();
        let window = Duration::from_secs(60);
        let entries = self.requests.entry(uid).or_default();
        while entries
            .front()
            .is_some_and(|timestamp| now.duration_since(*timestamp) >= window)
        {
            entries.pop_front();
        }
        if entries.len() >= maximum as usize {
            return false;
        }
        entries.push_back(now);
        true
    }
}

pub fn serve(state: Arc<AppState>) -> Result<()> {
    prepare_socket(&state.config)?;
    let listener = UnixListener::bind(&state.config.socket_path).with_context(|| {
        format!(
            "failed to bind IPC socket {}",
            state.config.socket_path.display()
        )
    })?;
    secure_socket(&state.config)?;
    tracing::info!(path = %state.config.socket_path.display(), "IPC server ready");

    let limiter = Arc::new(Mutex::new(RateLimiter::default()));
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let state = Arc::clone(&state);
                let limiter = Arc::clone(&limiter);
                std::thread::spawn(move || {
                    if let Err(error) = handle_connection(stream, &state, &limiter) {
                        tracing::warn!(%error, "IPC connection failed");
                    }
                });
            }
            Err(error) => tracing::warn!(%error, "failed to accept IPC connection"),
        }
    }
    Ok(())
}

pub fn client_request(socket_path: &Path, request: &IpcRequest) -> Result<IpcResponse> {
    let mut stream = UnixStream::connect(socket_path)
        .with_context(|| format!("failed to connect to {}", socket_path.display()))?;
    stream
        .set_read_timeout(Some(CONNECTION_TIMEOUT))
        .context("failed to configure IPC read timeout")?;
    stream
        .set_write_timeout(Some(CONNECTION_TIMEOUT))
        .context("failed to configure IPC write timeout")?;

    serde_json::to_writer(&mut stream, request).context("failed to encode IPC request")?;
    stream
        .write_all(b"\n")
        .context("failed to finish IPC request")?;
    stream.flush().context("failed to flush IPC request")?;

    let mut reader = BufReader::new(stream).take((MAX_REQUEST_BYTES + 1) as u64);
    let mut response = Vec::new();
    reader
        .read_until(b'\n', &mut response)
        .context("failed to read IPC response")?;
    if response.len() > MAX_REQUEST_BYTES {
        bail!("IPC response exceeded {MAX_REQUEST_BYTES} bytes");
    }
    serde_json::from_slice(&response).context("failed to decode IPC response")
}

fn handle_connection(
    mut stream: UnixStream,
    state: &AppState,
    limiter: &Mutex<RateLimiter>,
) -> Result<()> {
    stream
        .set_read_timeout(Some(CONNECTION_TIMEOUT))
        .context("failed to configure IPC read timeout")?;
    stream
        .set_write_timeout(Some(CONNECTION_TIMEOUT))
        .context("failed to configure IPC write timeout")?;

    let actor_uid = peer_uid(&stream).context("failed to read IPC peer credentials")?;
    if !peer_identity_allowed(&state.config, actor_uid) {
        return write_response(
            &mut stream,
            &IpcResponse::error("", code::UNAUTHORIZED, "IPC client is not authorized"),
        );
    }

    let allowed = limiter
        .lock()
        .map_err(|_| anyhow::anyhow!("rate limiter lock was poisoned"))?
        .allow(actor_uid, state.config.max_requests_per_minute);
    if !allowed {
        return write_response(
            &mut stream,
            &IpcResponse::error("", code::RATE_LIMITED, "IPC rate limit exceeded"),
        );
    }

    let mut input = Vec::new();
    BufReader::new(&stream)
        .take((MAX_REQUEST_BYTES + 1) as u64)
        .read_until(b'\n', &mut input)
        .context("failed to read IPC request")?;
    let request = match parse_request(&input) {
        Ok(request) => request,
        Err(error) => {
            let error_code = match &error {
                ProtocolError::UnsupportedVersion(_) => code::UNSUPPORTED_VERSION,
                _ => code::MALFORMED_REQUEST,
            };
            return write_response(
                &mut stream,
                &IpcResponse::error("", error_code, error.to_string()),
            );
        }
    };

    if !authenticate(&state.config, actor_uid, &request.auth) {
        tracing::warn!(actor_uid, "IPC authentication rejected");
        return write_response(
            &mut stream,
            &IpcResponse::error(
                &request.request_id,
                code::UNAUTHORIZED,
                "IPC authentication failed",
            ),
        );
    }

    let response = dispatch(actor_uid, &request, state);
    write_response(&mut stream, &response)
}

fn write_response(stream: &mut UnixStream, response: &IpcResponse) -> Result<()> {
    serde_json::to_writer(&mut *stream, response).context("failed to encode IPC response")?;
    stream
        .write_all(b"\n")
        .context("failed to finish IPC response")?;
    stream.flush().context("failed to flush IPC response")?;
    Ok(())
}

fn peer_identity_allowed(config: &DaemonConfig, uid: u32) -> bool {
    (uid == 0 && config.allow_root_cli) || config.manager_uid == Some(uid)
}

fn authenticate(config: &DaemonConfig, actor_uid: u32, supplied: &str) -> bool {
    if actor_uid == 0 && config.allow_root_cli {
        return true;
    }
    if config.manager_uid != Some(actor_uid) {
        return false;
    }
    let expected = match read_manager_token(&config.manager_token_path, actor_uid) {
        Ok(token) => token,
        Err(error) => {
            tracing::warn!(%error, "manager token is unavailable or insecure");
            return false;
        }
    };
    constant_time_eq(expected.as_bytes(), supplied.as_bytes())
}

fn read_manager_token(path: &Path, owner_uid: u32) -> Result<String> {
    let metadata = fs::symlink_metadata(path)
        .with_context(|| format!("failed to stat manager token {}", path.display()))?;
    if !metadata.file_type().is_file() || metadata.file_type().is_symlink() {
        bail!("manager token must be a regular file");
    }
    if metadata.uid() != owner_uid {
        bail!("manager token owner does not match the Manager UID");
    }
    if metadata.mode() & 0o077 != 0 {
        bail!("manager token must not be group/world accessible");
    }
    if metadata.len() > 256 {
        bail!("manager token is too large");
    }

    let token = fs::read_to_string(path)
        .with_context(|| format!("failed to read manager token {}", path.display()))?;
    let token = token.trim().to_owned();
    if token.len() != 64 || !token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        bail!("manager token must be exactly 32 bytes encoded as hexadecimal");
    }
    Ok(token)
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0_u8;
    for (left_byte, right_byte) in left.iter().zip(right) {
        difference |= left_byte ^ right_byte;
    }
    difference == 0
}

#[allow(unsafe_code)]
fn peer_uid(stream: &UnixStream) -> Result<u32> {
    let mut credentials = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut length = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: `credentials` and `length` are valid writable buffers with the
    // exact Linux `ucred` ABI size. `stream` owns a live Unix socket descriptor.
    let result = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            std::ptr::addr_of_mut!(credentials).cast(),
            std::ptr::addr_of_mut!(length),
        )
    };
    if result != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    if length as usize != std::mem::size_of::<libc::ucred>() {
        bail!("SO_PEERCRED returned an unexpected structure size");
    }
    Ok(credentials.uid)
}

fn prepare_socket(config: &DaemonConfig) -> Result<()> {
    let parent = config
        .socket_path
        .parent()
        .context("IPC socket path has no parent directory")?;
    fs::create_dir_all(parent)
        .with_context(|| format!("failed to create IPC socket directory {}", parent.display()))?;
    if !config.socket_path.exists() {
        return Ok(());
    }
    let metadata = fs::symlink_metadata(&config.socket_path).with_context(|| {
        format!(
            "failed to inspect existing socket {}",
            config.socket_path.display()
        )
    })?;
    if !metadata.file_type().is_socket() {
        bail!(
            "refusing to replace non-socket path {}",
            config.socket_path.display()
        );
    }
    fs::remove_file(&config.socket_path).with_context(|| {
        format!(
            "failed to remove stale socket {}",
            config.socket_path.display()
        )
    })
}

#[allow(unsafe_code)]
fn secure_socket(config: &DaemonConfig) -> Result<()> {
    let mode = if config.manager_uid.is_some() {
        0o660
    } else {
        0o600
    };
    fs::set_permissions(&config.socket_path, fs::Permissions::from_mode(mode)).with_context(
        || {
            format!(
                "failed to set permissions on {}",
                config.socket_path.display()
            )
        },
    )?;

    if let Some(manager_uid) = config.manager_uid {
        let path = CString::new(config.socket_path.as_os_str().as_bytes())
            .context("socket path contains a NUL byte")?;
        // SAFETY: `path` is a NUL-terminated CString. The daemon is expected to
        // run as root; the return code is checked before continuing.
        let result = unsafe { libc::chown(path.as_ptr(), 0, manager_uid) };
        if result != 0 {
            return Err(anyhow::Error::from(std::io::Error::last_os_error())).with_context(|| {
                format!(
                    "failed to assign Manager group to {}",
                    config.socket_path.display()
                )
            });
        }
    }
    Ok(())
}

pub fn request(
    command: impl Into<String>,
    uid: Option<u32>,
    auth: impl Into<String>,
    params: serde_json::Value,
) -> IpcRequest {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let counter = REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let request_id = format!("{}-{timestamp}-{counter}", std::process::id());
    IpcRequest {
        version: IPC_VERSION,
        request_id,
        command: command.into(),
        uid,
        auth: auth.into(),
        params,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_time_comparison_handles_equal_and_different_tokens() {
        assert!(constant_time_eq(b"abcd", b"abcd"));
        assert!(!constant_time_eq(b"abcd", b"abce"));
        assert!(!constant_time_eq(b"abcd", b"abc"));
    }

    #[test]
    fn rate_limiter_stops_after_configured_burst() {
        let mut limiter = RateLimiter::default();
        assert!(limiter.allow(10_234, 2));
        assert!(limiter.allow(10_234, 2));
        assert!(!limiter.allow(10_234, 2));
    }
}
