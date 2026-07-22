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
    pub fn new(window: WebviewWindow) -> Self {
        Self {
            window: Arc::new(window),
        }
    }

    #[allow(dead_code)]
    pub fn raw(&self) -> &WebviewWindow {
        &self.window
    }

    fn primary_monitor_work_area(&self) -> Result<MonitorWorkArea, WindowError> {
        let monitor = self
            .window
            .primary_monitor()
            .or_else(|_| self.window.current_monitor())
            .map_err(|e| WindowError::OperationFailed(e.to_string()))?
            .ok_or(WindowError::NotFound)?;

        let pos = *monitor.position();
        let size = *monitor.size();
        let _scale = monitor.scale_factor();

        Ok(work_area::primary_work_area_in_physical_px(
            monitor, pos, size,
        ))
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
        // Click-through is set once at init and intentionally not exposed
        // to the frontend. A buggy webview cannot trap the desktop.
        self.set_click_through(true)?;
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
        let work_area = self.primary_monitor_work_area()?;
        let geometry = WindowPlacementService::bottom_right(
            work_area,
            Self::logical_size(),
            DEFAULT_LOGICAL_MARGIN,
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
        Ok(if self.window.is_visible().unwrap_or(false) {
            WindowVisibility::Shown
        } else {
            WindowVisibility::Hidden
        })
    }
}

fn map_err(e: &tauri::Error) -> WindowError {
    WindowError::OperationFailed(e.to_string())
}
