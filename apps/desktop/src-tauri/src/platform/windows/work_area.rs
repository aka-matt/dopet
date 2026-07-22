//! Resolve the usable work area for the monitor the window currently
//! lives on. On Windows this means `MonitorFromWindow` plus
//! `GetMonitorInfoW`, NOT `SPI_GETWORKAREA` — that latter returns only
//! the primary desktop work area, which is wrong for secondary monitors
//! and for per-monitor taskbar layouts.

use tauri::{PhysicalPosition, PhysicalSize};

use crate::modules::window::MonitorWorkArea;

/// Raw HWND type used by both `windows-sys` and Tauri's runtime on
/// Windows: `*mut c_void`. We import as `isize` because Tauri's wrapper
/// exposes it that way and the conversion is a no-op cast.
pub type WindowHandle = isize;

#[cfg(target_os = "windows")]
#[must_use]
pub fn work_area_for_window_in_physical_px(
    hwnd: WindowHandle,
    fallback_pos: PhysicalPosition<i32>,
    fallback_size: PhysicalSize<u32>,
) -> MonitorWorkArea {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };

    unsafe {
        let monitor = MonitorFromWindow(hwnd as _, MONITOR_DEFAULTTONEAREST);
        if !monitor.is_null() {
            let mut info: MONITORINFO = zeroed();
            info.cbSize = u32::try_from(size_of::<MONITORINFO>()).unwrap_or(u32::MAX);
            if GetMonitorInfoW(monitor, &mut info) != 0 {
                let r: RECT = info.rcWork;
                let width = u32::try_from(r.right - r.left).unwrap_or(0);
                let height = u32::try_from(r.bottom - r.top).unwrap_or(0);
                if width > 0 && height > 0 {
                    return MonitorWorkArea {
                        x: r.left,
                        y: r.top,
                        width,
                        height,
                    };
                }
            }
        }
    }

    // Fallback: full monitor rect as reported by Tauri. Used when the
    // HWND hasn't been registered with the window manager yet (very
    // early in startup) or when GetMonitorInfoW fails.
    MonitorWorkArea {
        x: fallback_pos.x,
        y: fallback_pos.y,
        width: fallback_size.width,
        height: fallback_size.height,
    }
}

#[cfg(not(target_os = "windows"))]
#[must_use]
pub fn work_area_for_window_in_physical_px(
    _hwnd: WindowHandle,
    fallback_pos: PhysicalPosition<i32>,
    fallback_size: PhysicalSize<u32>,
) -> MonitorWorkArea {
    // Non-Windows builds: use the full monitor rect as a sensible
    // default. (v0.0.1 is Windows-only; this is for the type system.)
    MonitorWorkArea {
        x: fallback_pos.x,
        y: fallback_pos.y,
        width: fallback_size.width,
        height: fallback_size.height,
    }
}
