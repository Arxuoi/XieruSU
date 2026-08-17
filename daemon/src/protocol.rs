// SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

pub const IPC_VERSION: u32 = 1;
pub const MAX_REQUEST_BYTES: usize = 16 * 1024;

pub mod code {
    pub const OK: i32 = 0;
    pub const MALFORMED_REQUEST: i32 = 1001;
    pub const UNSUPPORTED_VERSION: i32 = 1002;
    pub const UNKNOWN_COMMAND: i32 = 1003;
    pub const INVALID_UID: i32 = 1004;
    pub const UNAUTHORIZED: i32 = 1005;
    pub const RATE_LIMITED: i32 = 1006;
    pub const KERNEL_ERROR: i32 = 2001;
    pub const STORAGE_ERROR: i32 = 3001;
    pub const INTERNAL_ERROR: i32 = 9000;
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IpcRequest {
    pub version: u32,
    #[serde(default)]
    pub request_id: String,
    pub command: String,
    #[serde(default)]
    pub uid: Option<u32>,
    #[serde(default)]
    pub auth: String,
    #[serde(default)]
    pub params: Value,
}

impl IpcRequest {
    pub fn validate_shape(&self) -> Result<(), ProtocolError> {
        if self.version != IPC_VERSION {
            return Err(ProtocolError::UnsupportedVersion(self.version));
        }
        if self.command.is_empty() || self.command.len() > 64 {
            return Err(ProtocolError::InvalidCommand);
        }
        if self.request_id.len() > 128 {
            return Err(ProtocolError::InvalidRequestId);
        }
        if self.auth.len() > 256 {
            return Err(ProtocolError::InvalidAuth);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IpcResponse {
    pub version: u32,
    pub request_id: String,
    pub success: bool,
    pub code: i32,
    pub message: String,
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub data: Value,
}

impl IpcResponse {
    pub fn ok(request_id: impl Into<String>, message: impl Into<String>, data: Value) -> Self {
        Self {
            version: IPC_VERSION,
            request_id: request_id.into(),
            success: true,
            code: code::OK,
            message: message.into(),
            data,
        }
    }

    pub fn error(
        request_id: impl Into<String>,
        error_code: i32,
        message: impl Into<String>,
    ) -> Self {
        Self {
            version: IPC_VERSION,
            request_id: request_id.into(),
            success: false,
            code: error_code,
            message: message.into(),
            data: Value::Null,
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProtocolError {
    #[error("request exceeds {MAX_REQUEST_BYTES} bytes")]
    TooLarge,
    #[error("malformed JSON request: {0}")]
    Malformed(String),
    #[error("unsupported protocol version {0}")]
    UnsupportedVersion(u32),
    #[error("command must contain 1..64 bytes")]
    InvalidCommand,
    #[error("request_id is too long")]
    InvalidRequestId,
    #[error("authentication field is too long")]
    InvalidAuth,
}

pub fn parse_request(line: &[u8]) -> Result<IpcRequest, ProtocolError> {
    if line.len() > MAX_REQUEST_BYTES {
        return Err(ProtocolError::TooLarge);
    }
    let request: IpcRequest = serde_json::from_slice(line)
        .map_err(|error| ProtocolError::Malformed(error.to_string()))?;
    request.validate_shape()?;
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_extensible_version_one_request() -> Result<(), ProtocolError> {
        let request = parse_request(
            br#"{"version":1,"request_id":"abc","command":"allow_uid","uid":10234,"future_field":true}"#,
        )?;
        assert_eq!(request.uid, Some(10_234));
        Ok(())
    }

    #[test]
    fn rejects_future_protocol_version() {
        let error = parse_request(br#"{"version":2,"command":"status"}"#);
        assert_eq!(error, Err(ProtocolError::UnsupportedVersion(2)));
    }

    #[test]
    fn rejects_oversized_payload_before_json_parse() {
        let input = vec![b'a'; MAX_REQUEST_BYTES + 1];
        assert_eq!(parse_request(&input), Err(ProtocolError::TooLarge));
    }
}
