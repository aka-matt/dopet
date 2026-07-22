//! Tauri-backed implementation of `WindowPort`.

use std::sync::Arc;

use dopet_core::{WindowError, WindowPort, WindowVisibility};
use tauri::{PhysicalPosition, PhysicalSize, WebviewWindow};

use super::placement::{
    MonitorWorkArea, WindowPlacementService, WindowSize, DEFAULT_LOGICAL_HEIGHT,
    DEFAULT_LOGICAL_MARGIN, DEFAULT_LOGICAL_WIDTH,
};
use crate::platform::windows::work_area;

/// `WindowService` is cheaply cloneable: it only holds an `Arc` to the
/// underlying `WebviewWindow`.
#[derive(Clone)]
pub struct WindowService {
    window: Arc<WebviewWindow>,
}

impl WindowService {
    #[must_use]
    pub fn new(window: WebviewWindow) -> Self {
        Self {
            window: Arc::new(window),
        }
    }

    fn monitor_work_area(&self) -> Result<(MonitorWorkArea, f64), WindowError> {
        let monitor = self
            .window
            .primary_monitor()
            .or_else(|_| self.window.current_monitor())
            .map_err(|e| WindowError::OperationFailed(e.to_string()))?
            .ok_or(WindowError::NotFound)?;

        let pos = *monitor.position();
        let size = *monitor.size();
        let scale = monitor.scale_factor();

        // Tauri 2's `WebviewWindow::hwnd()` is only available on
        // desktop platforms. On Windows it returns the raw HWND.
        #[cfg(target_os = "windows")]
        let hwnd = self
            .window
            .hwnd()
            .map_err(|e| WindowError::OperationFailed(e.to_string()))?
            .0 as isize;
        #[cfg(not(target_os = "windows"))]
        let hwnd = 0isize;

        let work_area = work_area::work_area_for_window_in_physical_px(hwnd, pos, size);
        Ok((work_area, scale))
    }

    fn logical_size() -> WindowSize {
        WindowSize {
            width: DEFAULT_LOGICAL_WIDTH,
            height: DEFAULT_LOGICAL_HEIGHT,
        }
    }
}

impl WindowPort for WindowService {
    fn prepare_main_window(&self) -> Result<(), WindowError> {
        // Enforce the overlay's window flags from Rust, the same way
        // `move_to_default_position` enforces size/position. The config
        // declares intent, but `tauri.windows.conf.json` is JSON Merge
        // Patch (RFC 7386) — an `app.windows` array there would REPLACE
        // (not merge with) the base array and silently strip these flags,
        // turning the overlay into a normal titled taskbar window. Setting
        // them here guarantees the behaviour regardless of config drift.
        self.window
            .set_decorations(false)
            .map_err(|e| map_err(&e))?;
        self.window
            .set_skip_taskbar(true)
            .map_err(|e| map_err(&e))?;
        self.window
            .set_always_on_top(true)
            .map_err(|e| map_err(&e))?;

        // Click-through stays OFF: the user drags the visible surface to
        // reposition the window, so the webview must receive cursor
        // events (mousedown -> `startDragging`). Toggling click-through
        // is still intentionally not exposed to the frontend — a buggy
        // webview must not be able to trap the desktop.
        self.set_click_through(false)?;
        Ok(())
    }

    fn show_main_window(&self) -> Result<(), WindowError> {
        self.window.show().map_err(|e| map_err(&e))?;
        Ok(())
    }

    fn hide_main_window(&self) -> Result<(), WindowError> {
        self.window.hide().map_err(|e| map_err(&e))?;
        Ok(())
    }

    fn set_click_through(&self, enabled: bool) -> Result<(), WindowError> {
        self.window
            .set_ignore_cursor_events(enabled)
            .map_err(|e| map_err(&e))
    }

    fn move_to_default_position(&self) -> Result<(), WindowError> {
        let (work_area, scale_factor) = self.monitor_work_area()?;
        let geometry = WindowPlacementService::bottom_right(
            work_area,
            Self::logical_size(),
            DEFAULT_LOGICAL_MARGIN,
            scale_factor,
        );

        let pos = PhysicalPosition::new(geometry.x, geometry.y);
        let phys = PhysicalSize::new(geometry.width, geometry.height);

        self.window
            .set_position(pos)
            .map_err(|e| WindowError::OperationFailed(e.to_string()))?;
        self.window
            .set_size(phys)
            .map_err(|e| WindowError::OperationFailed(e.to_string()))?;
        Ok(())
    }

    fn visibility(&self) -> Result<WindowVisibility, WindowError> {
        // A failed query must surface as an error, not be swallowed
        // into `Hidden` — otherwise the tray would mask the root cause
        // and try to `show` a window whose handle is broken (review
        // Medium #4).
        let visible = self.window.is_visible().map_err(|e| map_err(&e))?;
        Ok(if visible {
            WindowVisibility::Shown
        } else {
            WindowVisibility::Hidden
        })
    }
}

fn map_err(e: &tauri::Error) -> WindowError {
    WindowError::OperationFailed(e.to_string())
}
