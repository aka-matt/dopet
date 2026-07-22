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

use std::sync::Arc;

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
    let app = tauri::Builder::default()
        // Managed as `Arc<AppState>` so the tray service, this window
        // event handler, and the lifecycle command all share ONE set of
        // atomics. Managing a bare `AppState` and `.clone()`-ing it used
        // to fork the flags: the tray set `quit_requested` on a private
        // copy this handler never observed (review High #3).
        .manage(Arc::new(AppState::default()))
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
                // Only an ordinary user close is converted to hide. A
                // quit that already passed through the tray sets the
                // shared flag and is allowed; Windows session end never
                // reaches this handler as a close request (see below).
                let state = window.app_handle().state::<Arc<AppState>>();
                if state.quit_requested() {
                    return;
                }
                if window.hide().is_err() {
                    eprintln!("[dopet][WARN] hide on close failed");
                }
                api.prevent_close();
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building dopet");

    // `ExitRequested` is never vetoed: the tray "Quit" path
    // (`AppHandle::exit`) and Windows session end / system shutdown must
    // always succeed (plan §10.5). On session end, tao maps
    // `WM_ENDSESSION` to an event-loop exit rather than a window close
    // request, so the close-to-hide policy above cannot block shutdown.
    app.run(|_app_handle, event| {
        if let tauri::RunEvent::ExitRequested { .. } = event {
            // Intentionally no `api.prevent_exit()`.
        }
    });
}
