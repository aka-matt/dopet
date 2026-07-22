//! Tray menu builder. v0.0.1 ships exactly two items: show/hide and quit.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, Runtime};

pub const ITEM_TOGGLE: &str = "dopet_toggle";
pub const ITEM_QUIT: &str = "dopet_quit";

/// Build the tray menu (显示/隐藏 / separator / 退出).
///
/// # Errors
///
/// Returns `tauri::Error::MenuItem` if either `MenuItem::with_id` or
/// `Menu::with_items` fails. v0.0.1 treats menu construction as a fatal
/// startup error — surfacing it here means callers can route it through
/// `expect` at the tray install site.
pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let toggle = MenuItem::with_id(app, ITEM_TOGGLE, "显示/隐藏", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, ITEM_QUIT, "退出", true, None::<&str>)?;
    Menu::with_items(app, &[&toggle, &separator, &quit])
}
