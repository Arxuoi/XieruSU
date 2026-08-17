// SPDX-License-Identifier: Apache-2.0

pub mod commands;
pub mod config;
pub mod ipc;
pub mod kernel;
pub mod logging;
pub mod policy;
pub mod protocol;

pub const VERSION: &str = env!("XIERUSU_BUILD_VERSION");

