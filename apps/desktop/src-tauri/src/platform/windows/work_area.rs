//! Compute the usable work area for the primary monitor.
//!
//! On Windows, the platform layer subtracts the taskbar from the monitor
//! rect. We use `SystemParametersInfoW` with `SPI_GETWORKAREA` when
//! available; if the call fails (e.g. explorer.exe hasn't initialised yet)
//! we fall back to the full monitor rect so the greeting window still
//! appears somewhere reasonable.

use tauri::{Monitor, PhysicalPosition, PhysicalSize};

use crate::modules::window::MonitorWorkArea;

#[cfg(target_os = "windows")]
pub fn primary_work_area_in_physical_px(
    _monitor: Monitor,
    fallback_pos: PhysicalPosition<i32>,
    fallback_size: PhysicalSize<u32>,
) -> MonitorWorkArea {
    use std::mem::MaybeUninit;
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETWORKAREA};

    unsafe {
        let mut rect = MaybeUninit::<RECT>::zeroed();
        let ok = SystemParametersInfoW(SPI_GETWORKAREA, 0, rect.as_mut_ptr().cast(), 0);
        if ok != 0 {
            let r = rect.assume_init();
            let width = u32::try_from(r.right - r.left).unwrap_or(0);
            let height = u32::try_from(r.bottom - r.top).unwrap_or(0);
            return MonitorWorkArea {
                x: r.left,
                y: r.top,
                width,
                height,
            };
        }
    }

    MonitorWorkArea {
        x: fallback_pos.x,
        y: fallback_pos.y,
        width: fallback_size.width,
        height: fallback_size.height,
    }
}

#[cfg(not(target_os = "windows"))]
pub fn primary_work_area_in_physical_px(
    _monitor: Monitor,
    fallback_pos: PhysicalPosition<i32>,
    fallback_size: PhysicalSize<u32>,
) -> MonitorWorkArea {
    MonitorWorkArea {
        x: fallback_pos.x,
        y: fallback_pos.y,
        width: fallback_size.width,
        height: fallback_size.height,
    }
}
