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
    pub fn new(window: Arc<dyn WindowPort>, _state: AppState) -> Self {
        Self { window }
    }

    /// Show the main window if the frontend hasn't already done so.
    ///
    /// # Errors
    ///
    /// - `AppErrorCode::WindowNotFound` if the underlying window handle
    ///   is missing.
    /// - `AppErrorCode::WindowOperationFailed` if the platform refuses
    ///   to show the window (e.g. during session tear-down, or when the
    ///   desktop hasn't been reached yet). The error is **not**
    ///   retried automatically; the caller decides whether to retry.
    pub fn handle_frontend_ready(&self, state: &AppState) -> Result<FrontendReadyResult, AppError> {
        if !state.mark_frontend_ready() {
            // Already shown — return success without re-showing.
            return Ok(FrontendReadyResult::shown());
        }
        self.window
            .show_main_window()
            .map_err(|e| window_err_to_app_err(&e))?;
        Ok(FrontendReadyResult::shown())
    }
}

fn window_err_to_app_err(err: &dopet_core::WindowError) -> AppError {
    let code = match err {
        dopet_core::WindowError::NotFound => AppErrorCode::WindowNotFound,
        dopet_core::WindowError::OperationFailed(_) => AppErrorCode::WindowOperationFailed,
    };
    AppError::new(code, err.to_string(), false)
}
