//! `lifecycle_frontend_ready` command handler.

use dopet_contracts::FrontendReadyResult;
use tauri::State;

use crate::modules::lifecycle::LifecycleService;
use crate::state::AppState;

/// Invoked by the frontend after the first paint. Returns the visibility
/// result; in v0.0.1 the window is always shown by this call.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn frontend_ready(
    service: State<'_, LifecycleService>,
    state: State<'_, AppState>,
) -> Result<FrontendReadyResult, String> {
    let state_ref = state.inner();
    service
        .handle_frontend_ready(state_ref)
        .map_err(|e| e.to_string())
}
