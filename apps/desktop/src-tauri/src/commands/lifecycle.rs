//! `lifecycle_frontend_ready` command handler.

use std::sync::Arc;

use dopet_contracts::FrontendReadyResult;
use tauri::State;

use crate::modules::lifecycle::LifecycleService;
use crate::state::AppState;

/// Invoked by the frontend after the first paint. Returns the visibility
/// result; in v0.0.1 the window is always shown by this call.
///
/// The managed state is the shared `Arc<AppState>` — the same instance
/// the tray service and the window-event handler use (review High #3).
///
/// Errors are returned as the structured `AppError` envelope (see
/// `crates/dopet-contracts::AppError`) so the frontend can route on
/// `code` rather than parse a string.
///
/// # Errors
///
/// - `AppErrorCode::WindowNotFound` if the main window handle has been
///   destroyed (extraordinarily rare; the window is created during
///   bootstrap). Not retryable.
/// - `AppErrorCode::WindowOperationFailed` if `WebviewWindow::show`
///   fails, e.g. when the desktop session is being torn down. Retryable:
///   the ready flag is only committed after a successful `show()`, so a
///   retry re-attempts it.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn frontend_ready(
    service: State<'_, LifecycleService>,
    state: State<'_, Arc<AppState>>,
) -> Result<FrontendReadyResult, dopet_contracts::AppError> {
    service.handle_frontend_ready(state.inner())
}
