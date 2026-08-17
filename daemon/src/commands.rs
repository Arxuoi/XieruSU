// SPDX-License-Identifier: Apache-2.0

use std::sync::Mutex;

use serde_json::{Value, json};

use crate::config::{DaemonConfig, validate_managed_uid};
use crate::kernel::{KernelInterface, KernelStatus};
use crate::logging::{AuditEvent, AuditLogger};
use crate::policy::{PolicyDecision, PolicyStore};
use crate::protocol::{IpcRequest, IpcResponse, code};
use crate::VERSION;

pub struct AppState {
    pub config: DaemonConfig,
    pub kernel: Mutex<Box<dyn KernelInterface>>,
    pub policies: Mutex<PolicyStore>,
    pub audit: AuditLogger,
}

impl AppState {
    pub fn new(
        config: DaemonConfig,
        kernel: Box<dyn KernelInterface>,
        policies: PolicyStore,
        audit: AuditLogger,
    ) -> Self {
        Self {
            config,
            kernel: Mutex::new(kernel),
            policies: Mutex::new(policies),
            audit,
        }
    }

    pub fn reconcile_policies(&self) -> anyhow::Result<()> {
        let records = self
            .policies
            .lock()
            .map_err(|_| anyhow::anyhow!("policy lock was poisoned"))?
            .list();
        let mut kernel = self
            .kernel
            .lock()
            .map_err(|_| anyhow::anyhow!("kernel lock was poisoned"))?;
        for record in records {
            kernel.set_policy(record.uid, record.decision)?;
        }
        Ok(())
    }
}

pub fn dispatch(actor_uid: u32, request: &IpcRequest, state: &AppState) -> IpcResponse {
    let result = match request.command.as_str() {
        "ping" => Ok(("pong".to_owned(), json!({"daemon_version": VERSION}))),
        "version" => handle_version(state),
        "status" => handle_status(state),
        "list" => handle_list(state),
        "check_uid" => request
            .uid
            .ok_or_else(|| CommandError::invalid_uid("uid is required"))
            .and_then(|uid| handle_check(uid, state)),
        "allow_uid" => request
            .uid
            .ok_or_else(|| CommandError::invalid_uid("uid is required"))
            .and_then(|uid| set_policy(uid, PolicyDecision::Allow, state)),
        "deny_uid" => request
            .uid
            .ok_or_else(|| CommandError::invalid_uid("uid is required"))
            .and_then(|uid| set_policy(uid, PolicyDecision::Deny, state)),
        "revoke_uid" => request
            .uid
            .ok_or_else(|| CommandError::invalid_uid("uid is required"))
            .and_then(|uid| set_policy(uid, PolicyDecision::Ask, state)),
        "logs" => handle_logs(request, state),
        "clear_logs" => state
            .audit
            .clear()
            .map(|()| ("Audit log cleared".to_owned(), Value::Null))
            .map_err(|error| CommandError::storage(error.to_string())),
        _ => Err(CommandError::new(
            code::UNKNOWN_COMMAND,
            format!("unknown command: {}", request.command),
        )),
    };

    let response = match result {
        Ok((message, data)) => IpcResponse::ok(&request.request_id, message, data),
        Err(error) => IpcResponse::error(&request.request_id, error.code, error.message),
    };

    let audit_event = AuditEvent::new(
        actor_uid,
        &request.command,
        request.uid,
        response.success,
        response.code,
        &response.message,
    );
    if let Err(error) = state.audit.record(&audit_event) {
        tracing::error!(%error, "failed to record audit event");
    }
    response
}

fn handle_version(state: &AppState) -> CommandResult {
    let mut kernel = state
        .kernel
        .lock()
        .map_err(|_| CommandError::internal("kernel lock was poisoned"))?;
    let kernel_version = kernel
        .version()
        .map_err(|error| CommandError::kernel(error.to_string()))?;
    Ok((
        "Version query completed".to_owned(),
        json!({
            "daemon": VERSION,
            "kernel": kernel_version,
            "protocol": crate::protocol::IPC_VERSION,
            "kernel_abi": crate::kernel::ABI_VERSION
        }),
    ))
}

fn handle_status(state: &AppState) -> CommandResult {
    let mut kernel = state
        .kernel
        .lock()
        .map_err(|_| CommandError::internal("kernel lock was poisoned"))?;
    let status = kernel
        .status()
        .map_err(|error| CommandError::kernel(error.to_string()))?;
    Ok(("XieruSU is active".to_owned(), status_json(&status)))
}

fn handle_list(state: &AppState) -> CommandResult {
    let records = state
        .policies
        .lock()
        .map_err(|_| CommandError::internal("policy lock was poisoned"))?
        .list();
    Ok((
        format!("{} policy record(s)", records.len()),
        json!({"policies": records}),
    ))
}

fn handle_check(uid: u32, state: &AppState) -> CommandResult {
    validate_managed_uid(uid).map_err(|error| CommandError::invalid_uid(error.to_string()))?;
    let decision = state
        .kernel
        .lock()
        .map_err(|_| CommandError::internal("kernel lock was poisoned"))?
        .check_uid(uid)
        .map_err(|error| CommandError::kernel(error.to_string()))?;
    Ok((
        format!("UID {uid} policy queried"),
        json!({"uid": uid, "decision": decision}),
    ))
}

fn set_policy(uid: u32, decision: PolicyDecision, state: &AppState) -> CommandResult {
    validate_managed_uid(uid).map_err(|error| CommandError::invalid_uid(error.to_string()))?;

    let mut kernel = state
        .kernel
        .lock()
        .map_err(|_| CommandError::internal("kernel lock was poisoned"))?;
    let old_kernel_policy = kernel
        .check_uid(uid)
        .map_err(|error| CommandError::kernel(error.to_string()))?;
    kernel
        .set_policy(uid, decision)
        .map_err(|error| CommandError::kernel(error.to_string()))?;

    let mut policies = state
        .policies
        .lock()
        .map_err(|_| CommandError::internal("policy lock was poisoned"))?;
    let previous = policies
        .set(uid, decision)
        .map_err(|error| CommandError::storage(error.to_string()))?;
    if let Err(error) = policies.persist() {
        policies.restore(uid, previous);
        if let Err(rollback_error) = kernel.set_policy(uid, old_kernel_policy) {
            tracing::error!(%rollback_error, "failed to roll back kernel policy");
        }
        return Err(CommandError::storage(error.to_string()));
    }

    let verb = match decision {
        PolicyDecision::Allow => "allowed",
        PolicyDecision::Deny => "denied",
        PolicyDecision::Ask => "reset to ask",
    };
    Ok((
        format!("UID {uid} {verb}"),
        json!({"uid": uid, "decision": decision}),
    ))
}

fn handle_logs(request: &IpcRequest, state: &AppState) -> CommandResult {
    let limit = request
        .params
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(200)
        .clamp(1, 500) as usize;
    let events = state
        .audit
        .read_tail(limit)
        .map_err(|error| CommandError::storage(error.to_string()))?;
    Ok((
        format!("{} audit event(s)", events.len()),
        json!({"events": events}),
    ))
}

fn status_json(status: &KernelStatus) -> Value {
    json!({
        "active": status.active,
        "daemon_running": true,
        "daemon_version": VERSION,
        "kernel_version": status.version,
        "allow_count": status.allow_count,
        "deny_count": status.deny_count,
        "daemon_sessions": status.daemon_sessions,
        "protocol": crate::protocol::IPC_VERSION,
        "kernel_abi": crate::kernel::ABI_VERSION
    })
}

type CommandResult = Result<(String, Value), CommandError>;

#[derive(Debug)]
struct CommandError {
    code: i32,
    message: String,
}

impl CommandError {
    fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    fn invalid_uid(message: impl Into<String>) -> Self {
        Self::new(code::INVALID_UID, message)
    }

    fn kernel(message: impl Into<String>) -> Self {
        Self::new(code::KERNEL_ERROR, message)
    }

    fn storage(message: impl Into<String>) -> Self {
        Self::new(code::STORAGE_ERROR, message)
    }

    fn internal(message: impl Into<String>) -> Self {
        Self::new(code::INTERNAL_ERROR, message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::MockKernel;
    use crate::protocol::IPC_VERSION;

    fn state(name: &str) -> AppState {
        let base = std::env::temp_dir().join(format!("xierusu-command-{name}"));
        let config = DaemonConfig {
            policy_path: base.with_extension("policy.json"),
            audit_log_path: base.with_extension("audit.jsonl"),
            ..DaemonConfig::default()
        };
        let policy = PolicyStore::load(config.policy_path.clone()).unwrap_or_else(|error| {
            panic!("test policy store should load: {error}");
        });
        AppState::new(
            config.clone(),
            Box::new(MockKernel::default()),
            policy,
            AuditLogger::new(config.audit_log_path),
        )
    }

    fn request(command: &str, uid: Option<u32>) -> IpcRequest {
        IpcRequest {
            version: IPC_VERSION,
            request_id: "test".to_owned(),
            command: command.to_owned(),
            uid,
            auth: String::new(),
            params: Value::Null,
        }
    }

    #[test]
    fn allow_then_list_persists_policy() {
        let state = state("allow-list");
        let response = dispatch(0, &request("allow_uid", Some(10_234)), &state);
        assert!(response.success, "{}", response.message);
        let listed = dispatch(0, &request("list", None), &state);
        assert!(listed.success);
        assert_eq!(listed.data["policies"][0]["uid"], 10_234);
        let _ = std::fs::remove_file(&state.config.policy_path);
        let _ = std::fs::remove_file(&state.config.audit_log_path);
    }

    #[test]
    fn invalid_uid_never_reaches_kernel() {
        let state = state("invalid-uid");
        let response = dispatch(0, &request("allow_uid", Some(0)), &state);
        assert!(!response.success);
        assert_eq!(response.code, code::INVALID_UID);
        let _ = std::fs::remove_file(&state.config.audit_log_path);
    }
}
