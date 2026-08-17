// SPDX-License-Identifier: Apache-2.0

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use xierusd::commands::AppState;
use xierusd::config::{DEFAULT_CONFIG_PATH, DaemonConfig};
use xierusd::ipc;
use xierusd::kernel::{KernelInterface, MockKernel, RealKernel};
use xierusd::logging::{self, AuditLogger};
use xierusd::policy::PolicyStore;

#[derive(Debug, Parser)]
#[command(name = "xierusd", version, about = "XieruSU privileged policy daemon")]
struct Cli {
    #[arg(long, global = true, default_value = DEFAULT_CONFIG_PATH)]
    config: PathBuf,
    #[arg(long, global = true)]
    socket: Option<PathBuf>,
    #[command(subcommand)]
    command: CliCommand,
}

#[derive(Debug, Subcommand)]
enum CliCommand {
    /// Run the privileged IPC service in the foreground.
    Serve {
        /// Use an in-memory kernel backend for host development only.
        #[arg(long)]
        mock_kernel: bool,
    },
    /// Query daemon and kernel status.
    Status,
    /// Query protocol, daemon, and kernel versions.
    Version,
    /// List persisted UID policies.
    List,
    /// Allow root requests from a UID.
    Allow { uid: u32 },
    /// Deny root requests from a UID.
    Deny { uid: u32 },
    /// Return a UID to Ask/default state.
    Revoke { uid: u32 },
    /// Query a single UID policy.
    Check { uid: u32 },
    /// Print recent audit events.
    Logs {
        #[arg(long, default_value_t = 200)]
        limit: u32,
    },
    /// Clear the audit log, retaining a clear event.
    ClearLogs,
}

fn main() -> Result<()> {
    logging::init();
    let cli = Cli::parse();
    match cli.command {
        CliCommand::Serve { mock_kernel } => serve(cli.config, cli.socket, mock_kernel),
        command => run_client(cli.config, cli.socket, command),
    }
}

fn serve(config_path: PathBuf, socket_override: Option<PathBuf>, mock_kernel: bool) -> Result<()> {
    let mut config = DaemonConfig::load_or_create(&config_path)?;
    if let Some(socket) = socket_override {
        config.socket_path = socket;
    }
    config.validate()?;

    let kernel: Box<dyn KernelInterface> = if mock_kernel {
        tracing::warn!("using host-only mock kernel backend");
        Box::new(MockKernel::default())
    } else {
        Box::new(
            RealKernel::connect(&config.kernel_device).with_context(|| {
                format!(
                    "failed to connect to kernel component {}",
                    config.kernel_device.display()
                )
            })?,
        )
    };
    let policies = PolicyStore::load(config.policy_path.clone())?;
    let audit = AuditLogger::new(config.audit_log_path.clone());
    let state = Arc::new(AppState::new(config, kernel, policies, audit));
    state
        .reconcile_policies()
        .context("failed to reconcile persisted policies with the kernel")?;
    ipc::serve(state)
}

fn run_client(
    config_path: PathBuf,
    socket_override: Option<PathBuf>,
    command: CliCommand,
) -> Result<()> {
    let mut config = DaemonConfig::load(&config_path)?;
    if let Some(socket) = socket_override {
        config.socket_path = socket;
    }
    let auth = read_optional_token(&config.manager_token_path);
    let (name, uid, params) = match command {
        CliCommand::Status => ("status", None, Value::Null),
        CliCommand::Version => ("version", None, Value::Null),
        CliCommand::List => ("list", None, Value::Null),
        CliCommand::Allow { uid } => ("allow_uid", Some(uid), Value::Null),
        CliCommand::Deny { uid } => ("deny_uid", Some(uid), Value::Null),
        CliCommand::Revoke { uid } => ("revoke_uid", Some(uid), Value::Null),
        CliCommand::Check { uid } => ("check_uid", Some(uid), Value::Null),
        CliCommand::Logs { limit } => ("logs", None, json!({"limit": limit})),
        CliCommand::ClearLogs => ("clear_logs", None, Value::Null),
        CliCommand::Serve { .. } => unreachable!("serve is handled before client dispatch"),
    };
    let request = ipc::request(name, uid, auth, params);
    let response = ipc::client_request(&config.socket_path, &request)?;
    println!("{}", serde_json::to_string_pretty(&response)?);
    if response.success {
        Ok(())
    } else {
        anyhow::bail!("daemon rejected request with code {}", response.code)
    }
}

fn read_optional_token(path: &std::path::Path) -> String {
    fs::read_to_string(path)
        .map(|value| value.trim().to_owned())
        .unwrap_or_default()
}

