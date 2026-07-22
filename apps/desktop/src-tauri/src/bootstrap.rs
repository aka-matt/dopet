//! Composition-time wiring: configure the main window, click-through,
//! placement, and tray. Called once from `lib.rs::run`.

pub mod plugins;

use std::sync::Arc;

use dopet_core::WindowPort;
use tauri::{App, Manager};

use crate::modules::lifecycle::LifecycleService;
use crate::modules::tray::TrayService;
use crate::modules::window::WindowService;
use crate::state::AppState;

/// All one-time setup. Errors abort startup — surfaced via `lib.rs`'s
/// `.expect(...)` so the failure is visible during `tauri dev`.
///
/// # Errors
///
/// Any of:
/// - the "main" window was not created by Tauri's setup hook (a
///   misconfigured `tauri.conf.json` `windows` array),
/// - `prepare_main_window` or `move_to_default_position` fails (e.g.
///   the `WebView2` host can't be reached, the DPI monitor handle is
///   unavailable, or `SetProcessDpiAwarenessContext` rejection),
/// - the tray icon fails to install (the embedded `icons/tray.png`
///   fails to decode, or the menu builder hit a Windows API limit).
///
/// All are surfaced through `Box<dyn std::error::Error>` so callers
/// only need `Display` and `Debug`. v0.0.1 aborts startup on any of
/// these — silent fallback would be worse than a visible crash.
pub fn configure(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    plugins::register(app);

    let window = app
        .get_webview_window("main")
        .ok_or("main window not found")?;
    // `lib.rs` manages an `Arc<AppState>`; cloning the Arc shares the
    // same atomics with the lifecycle command and the window-event
    // handler. A by-value copy would silently fork the quit flag (see
    // review High #3).
    let state: Arc<AppState> = app.state::<Arc<AppState>>().inner().clone();

    let window_service = WindowService::new(window);
    window_service.prepare_main_window()?;
    window_service.move_to_default_position()?;

    // Wrap the concrete Tauri-backed service in the port trait so the
    // lifecycle and tray services depend on `WindowPort`, not on Tauri
    // types. Makes them unit-testable with a mock port.
    let window_port: Arc<dyn WindowPort> = Arc::new(window_service);

    // Register the lifecycle service with the Tauri state container so
    // the `frontend_ready` command can resolve it via `State<'_, _>`.
    // Without this, the IPC handler fails to find the state and the
    // main window stays hidden forever (see review Important #1).
    let lifecycle = LifecycleService::new(window_port.clone());
    app.manage(lifecycle);

    let tray = TrayService::new(app.handle().clone(), state, window_port);
    tray.install()
        .map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) })?;

    Ok(())
}
