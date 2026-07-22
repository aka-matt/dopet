//! IPC command definitions shared between Rust handlers and TS clients.

use serde::{Deserialize, Serialize};

/// Name of the v0.0.1 lifecycle command invoked by the frontend after
/// the first paint. Kept in sync with `@dopet/contracts`.
pub const FRONTEND_READY_COMMAND: &str = "lifecycle_frontend_ready";

/// Result returned to the frontend once the main window has been shown.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrontendReadyResult {
    /// True when the main window is visible after this call.
    pub shown: bool,
}

impl FrontendReadyResult {
    #[must_use]
    pub const fn shown() -> Self {
        Self { shown: true }
    }
}
