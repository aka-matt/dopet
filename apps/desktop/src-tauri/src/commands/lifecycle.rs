//! `lifecycle_frontend_ready` command handler.

use dopet_contracts::FrontendReadyResult;
use tauri::State;

use crate::modules::lifecycle::LifecycleService;
use crate::state::AppState;

/// Invoked by the frontend after the first paint. Returns the visibility
/// result; in v0.0.1 the window is always shown by this call.
///
/// Errors are returned as the structured `AppError` envelope (see
/// `crates/dopet-contracts::AppError`) so the frontend can route on
/// `code` rather than parse a string.
///
/// # Errors
///
/// - `AppErrorCode::WindowNotFound` if the main window handle has been
///   destroyed (extraordinarily rare; the window is created during
///   bootstrap).
/// - `AppErrorCode::WindowOperationFailed` if `WebviewWindow::show`
///   fails, e.g. when the desktop session is being torn down.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn frontend_ready(
    service: State<'_, LifecycleService>,
    state: State<'_, AppState>,
) -> Result<FrontendReadyResult, dopet_contracts::AppError> {
    let state_ref = state.inner();
    service.handle_frontend_ready(state_ref)
}
