//! Tray service implementation.

use std::sync::Arc;

use dopet_core::WindowPort;
use tauri::{
    image::Image,
    menu::MenuEvent,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle,
};

use crate::modules::tray::menu::{self, ITEM_QUIT, ITEM_TOGGLE};
use crate::state::AppState;

/// Depends on the `WindowPort` trait (not the concrete Tauri
/// implementation) so it can be unit-tested with a mock port.
///
/// `state` is the shared `Arc<AppState>` managed by Tauri — the same
/// instance the window-event handler reads `quit_requested` from.
#[derive(Clone)]
pub struct TrayService {
    app: AppHandle,
    state: Arc<AppState>,
    window: Arc<dyn WindowPort>,
}

impl TrayService {
    pub fn new(app: AppHandle, state: Arc<AppState>, window: Arc<dyn WindowPort>) -> Self {
        Self { app, state, window }
    }

    /// Register the tray icon, menu, and click handlers.
    ///
    /// # Errors
    ///
    /// Returns the underlying `tauri::Error` if menu construction
    /// (`TrayService::install` → `menu::build`) or tray icon creation
    /// fails. Callers should treat install failure as fatal startup —
    /// the user has no obvious way to recover when the tray is missing.
    pub fn install(self) -> tauri::Result<()> {
        let menu = menu::build(&self.app)?;
        let icon = Self::load_icon()?;

        TrayIconBuilder::with_id("main-tray")
            .icon(icon)
            .tooltip("dopet")
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(handle_menu_closure(self.state.clone(), self.window.clone()))
            .on_tray_icon_event(handle_click_closure(self.window.clone()))
            .build(&self.app)?;
        Ok(())
    }

    fn load_icon() -> tauri::Result<Image<'static>> {
        // The tray PNG is embedded at compile time so dev and release
        // builds behave identically and a missing asset is a build
        // error, not an invisible runtime icon. Regenerate the art via
        // `scripts/make-icon.cjs`.
        const TRAY_PNG: &[u8] = include_bytes!("../../../icons/tray.png");
        Image::from_bytes(TRAY_PNG)
    }
}

fn handle_menu_closure(
    state: Arc<AppState>,
    window: Arc<dyn WindowPort>,
) -> impl Fn(&tauri::AppHandle, MenuEvent) + Send + Sync + 'static {
    move |app, event| match event.id().as_ref() {
        ITEM_TOGGLE => toggle_visibility(window.as_ref()),
        ITEM_QUIT => {
            state.request_quit();
            app.exit(0);
        }
        _ => {}
    }
}

fn handle_click_closure(
    window: Arc<dyn WindowPort>,
) -> impl Fn(&tauri::tray::TrayIcon, TrayIconEvent) + Send + Sync + 'static {
    move |_tray, event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            // Left-click toggles visibility directly.
            toggle_visibility(window.as_ref());
        }
    }
}

fn toggle_visibility(window: &dyn WindowPort) {
    match window.visibility() {
        Ok(dopet_core::WindowVisibility::Shown) => {
            if let Err(err) = window.hide_main_window() {
                eprintln!("[dopet][WARN] tray hide failed: {err}");
            }
        }
        Ok(dopet_core::WindowVisibility::Hidden) => {
            if let Err(err) = window.show_main_window() {
                eprintln!("[dopet][WARN] tray show failed: {err}");
            }
        }
        Err(err) => {
            eprintln!("[dopet][WARN] tray visibility query failed: {err}");
        }
    }
}
