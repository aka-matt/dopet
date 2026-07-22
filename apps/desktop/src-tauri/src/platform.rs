//! Platform-specific helpers. Windows-only logic lives here; the
//! composition root and modules never reach into Win32 directly.

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(not(target_os = "windows"))]
pub mod windows {
    //! Stub used when building on a non-Windows host for editor / typecheck
    //! workflows. Production builds always target Windows.
    use tauri::PhysicalPosition;
    use tauri::PhysicalSize;

    use crate::modules::window::MonitorWorkArea;

    pub fn primary_work_area_in_physical_px(
        _monitor: tauri::Monitor,
        pos: PhysicalPosition<i32>,
        size: PhysicalSize<u32>,
    ) -> MonitorWorkArea {
        MonitorWorkArea {
            x: pos.x,
            y: pos.y,
            width: size.width,
            height: size.height,
        }
    }
}
