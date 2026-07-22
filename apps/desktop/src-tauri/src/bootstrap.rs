//! Composition-time wiring: configure the main window, click-through,
//! placement, and tray. Called once from `lib.rs::run`.

pub mod plugins;

use dopet_core::WindowPort;
use tauri::{App, Manager};

use crate::modules::lifecycle::LifecycleService;
use crate::modules::tray::TrayService;
use crate::modules::window::WindowService;
use crate::state::AppState;

/// All one-time setup. Errors abort startup — surfaced via `lib.rs`'s
/// `.expect(...)` so the failure is visible during `tauri dev`.
pub fn configure(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    plugins::register(app);

    let window = app
        .get_webview_window("main")
        .ok_or("main window not found")?;
    let state = app.state::<AppState>();
    let state = state.inner().clone();

    let window_service = WindowService::new(window);
    window_service.prepare_main_window()?;
    window_service.move_to_default_position()?;

    let lifecycle = LifecycleService::new(window_service.clone(), state.clone());
    let _lifecycle_callback = lifecycle;

    let tray = TrayService::new(app.handle().clone(), state, window_service.clone());
    tray.install()
        .map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) })?;

    Ok(())
}
