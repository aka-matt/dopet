//! Tauri composition root.
//!
//! This file is intentionally minimal. It builds the `tauri::Builder`,
//! wires up `bootstrap::configure`, registers IPC handlers, installs
//! the close-to-hide policy, and runs. All business logic lives in
//! `bootstrap`, `commands`, and `modules`.

// Internal modules are exposed (`pub`) so integration tests in
// `tests/` can verify the service layer without going through Tauri.
// The desktop app is a binary, not a published crate, so there is no
// risk of leaking these types to downstream users.
pub mod bootstrap;
pub mod commands;
pub mod modules;
pub mod platform;
pub mod state;

use state::AppState;
use tauri::Manager;

/// Build the Tauri builder, wire up dependencies, and run the event loop.
///
/// # Panics
///
/// Panics when the Tauri runtime fails to start (for example, `WebView2`
/// is not installed). The composition root intentionally calls
/// `.expect(...)` on init failures so a missing prerequisite surfaces
/// immediately rather than being swallowed.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::lifecycle::frontend_ready
        ])
        .setup(|app| {
            bootstrap::configure(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.app_handle().state::<AppState>();
                if state.quit_requested() {
                    return;
                }
                if window.hide().is_err() {
                    eprintln!("[dopet][WARN] hide on close failed");
                }
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running dopet");
}
