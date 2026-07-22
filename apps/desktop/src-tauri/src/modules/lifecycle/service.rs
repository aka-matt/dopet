//! Lifecycle service implementation.

use std::sync::Arc;

use dopet_contracts::{AppError, AppErrorCode, FrontendReadyResult};
use dopet_core::WindowPort;
use tauri::{AppHandle, RunEvent, WindowEvent};

use crate::modules::window::WindowService;
use crate::state::AppState;

/// Owns the post-setup lifecycle of the application:
/// - shows the main window when the frontend signals ready
/// - drives the app-level `RunEvent::ExitRequested` so quit from the
///   tray closes cleanly.
#[derive(Clone)]
pub struct LifecycleService {
    window: Arc<WindowService>,
}

impl LifecycleService {
    #[must_use]
    pub fn new(window: WindowService, _state: AppState) -> Self {
        Self {
            window: Arc::new(window),
        }
    }

    /// Show the main window if the frontend hasn't already done so.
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

    /// Build a `RunEvent` callback that lets the app close cleanly when
    /// the user picked Quit from the tray. Kept for future use even if
    /// the v0.0.1 composition root relies on `lib.rs`'s
    /// `on_window_event` for the close-to-hide path.
    #[allow(dead_code)]
    pub fn exit_callback(
        state: Arc<AppState>,
    ) -> impl Fn(&AppHandle, &RunEvent) + Send + Sync + 'static {
        move |_app, event| {
            if let RunEvent::ExitRequested { api, .. } = event {
                if !state.quit_requested() {
                    api.prevent_exit();
                }
            }
            if let RunEvent::WindowEvent {
                label,
                event: WindowEvent::CloseRequested { api, .. },
                ..
            } = event
            {
                if label == "main" && !state.quit_requested() {
                    api.prevent_close();
                }
            }
        }
    }
}

fn window_err_to_app_err(err: &dopet_core::WindowError) -> AppError {
    let code = match err {
        dopet_core::WindowError::NotFound => AppErrorCode::WindowNotFound,
        dopet_core::WindowError::OperationFailed(_) => AppErrorCode::WindowOperationFailed,
    };
    AppError::new(code, err.to_string(), false)
}
