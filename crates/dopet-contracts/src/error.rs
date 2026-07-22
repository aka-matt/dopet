//! Structured error envelope shared with the frontend.
//!
//! Matches the TypeScript `AppErrorDto` shape in `@dopet/contracts`.

use serde::{Deserialize, Serialize};

/// Stable, machine-readable error codes. User-facing text is generated
/// by the frontend layer; the Rust side never ships raw provider or
/// platform strings to the UI.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AppErrorCode {
    WindowNotFound,
    WindowOperationFailed,
    LifecycleAlreadyReady,
    InvalidState,
    Internal,
}

/// Wire-format error envelope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppError {
    pub code: AppErrorCode,
    pub message: String,
    pub retryable: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub details: Option<serde_json::Value>,
}

impl AppError {
    #[must_use]
    pub fn new(code: AppErrorCode, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code,
            message: message.into(),
            retryable,
            details: None,
        }
    }

    #[must_use]
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for AppError {}
