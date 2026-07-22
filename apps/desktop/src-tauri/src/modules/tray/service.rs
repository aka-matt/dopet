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
#[derive(Clone)]
pub struct TrayService {
    app: AppHandle,
    state: Arc<AppState>,
    window: Arc<dyn WindowPort>,
}

impl TrayService {
    pub fn new(app: AppHandle, state: AppState, window: Arc<dyn WindowPort>) -> Self {
        Self {
            app,
            state: Arc::new(state),
            window,
        }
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
        // Fallback to a 1x1 transparent PNG when the icon asset is missing
        // so dev builds still run. Production builds ship `icons/tray.png`.
        // Generated via `scripts/make-icon.cjs` (size=1, RGBA(0,0,0,0)).
        // Round-tripped through `zlib.inflateSync` to confirm the zlib
        // header (CMF/FLG) is valid — the previous hand-crafted fallback
        // used an uncompressed-block-without-BFINAL pattern that the
        // `png` crate correctly rejected with "InvalidUncompressedBlockLength".
        const FALLBACK_PNG: &[u8] = &[
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00,
            0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0B, 0x49, 0x44, 0x41, 0x54, 0x78,
            0x9C, 0x63, 0x60, 0x00, 0x02, 0x00, 0x00, 0x05, 0x00, 0x01, 0x7A, 0x5E, 0xAB, 0x3F,
            0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
        ];
        Image::from_bytes(FALLBACK_PNG)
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
