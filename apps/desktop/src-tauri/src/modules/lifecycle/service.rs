//! Lifecycle service implementation.

use std::sync::Arc;

use dopet_contracts::{AppError, AppErrorCode, FrontendReadyResult};
use dopet_core::WindowPort;

use crate::state::AppState;

/// Owns the post-setup lifecycle of the application: shows the main
/// window when the frontend signals it has painted its first frame.
/// Close-to-hide and quit-from-tray live in `lib.rs::on_window_event`
/// and the tray service, respectively — keep that separation.
///
/// Depends on the `WindowPort` trait, not the concrete Tauri
/// implementation, so the service can be tested with a mock port.
#[derive(Clone)]
pub struct LifecycleService {
    window: Arc<dyn WindowPort>,
}

impl LifecycleService {
    #[must_use]
    pub fn new(window: Arc<dyn WindowPort>) -> Self {
        Self { window }
    }

    /// Show the main window if it hasn't been shown yet.
    ///
    /// The ready flag is committed **only after** a successful
    /// `show()`. If the platform refuses the first attempt (session
    /// switch, desktop not reached yet), the flag stays `false` so a
    /// later retry calls `show()` again — a transient failure can no
    /// longer leave the window hidden forever while the DTO claims it
    /// is visible (review Critical #1).
    ///
    /// # Errors
    ///
    /// - `AppErrorCode::WindowNotFound` if the underlying window handle
    ///   is missing (not retryable).
    /// - `AppErrorCode::WindowOperationFailed` if the platform refuses
    ///   to show the window. Marked retryable; the frontend retries a
    ///   bounded number of times.
    pub fn handle_frontend_ready(&self, state: &AppState) -> Result<FrontendReadyResult, AppError> {
        if state.frontend_ready() {
            // Already shown — a duplicate signal (StrictMode double
            // effect, frontend retry after a later failure) must not
            // re-show a window the user hid via the tray.
            return Ok(FrontendReadyResult::shown());
        }
        self.window
            .show_main_window()
            .map_err(|e| window_err_to_app_err(&e))?;
        state.mark_frontend_ready();
        Ok(FrontendReadyResult::shown())
    }
}

fn window_err_to_app_err(err: &dopet_core::WindowError) -> AppError {
    match err {
        dopet_core::WindowError::NotFound => {
            AppError::new(AppErrorCode::WindowNotFound, err.to_string(), false)
        }
        // Transient platform failures (desktop not ready yet, session
        // switch) are worth retrying — the ready flag was not committed,
        // so a retry re-attempts `show`.
        dopet_core::WindowError::OperationFailed(_) => {
            AppError::new(AppErrorCode::WindowOperationFailed, err.to_string(), true)
        }
    }
}
