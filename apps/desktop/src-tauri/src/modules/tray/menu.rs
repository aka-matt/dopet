//! Tray menu builder. v0.0.1 ships exactly two items: show/hide and quit.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, Runtime};

pub const ITEM_TOGGLE: &str = "dopet_toggle";
pub const ITEM_QUIT: &str = "dopet_quit";

pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let toggle = MenuItem::with_id(app, ITEM_TOGGLE, "显示/隐藏", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, ITEM_QUIT, "退出", true, None::<&str>)?;
    Menu::with_items(app, &[&toggle, &separator, &quit])
}
