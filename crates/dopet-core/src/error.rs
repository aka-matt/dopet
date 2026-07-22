//! Domain error types. Adapters convert these into structured IPC errors.

use thiserror::Error;

/// Errors raised by the window subsystem.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum WindowError {
    #[error("main window not found")]
    NotFound,
    #[error("window operation failed: {0}")]
    OperationFailed(String),
}

/// Top-level domain error used across business modules.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum CoreError {
    #[error(transparent)]
    Window(#[from] WindowError),
    #[error("invalid state: {0}")]
    InvalidState(String),
}
