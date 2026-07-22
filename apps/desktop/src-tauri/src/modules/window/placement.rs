//! Bottom-right default position with DPI / multi-monitor / taskbar
//! awareness. Pure logic — no Tauri handles — so it is unit-testable.

use dopet_core::WindowGeometry;

/// Logical right / bottom margin from the work area, in logical px.
pub const DEFAULT_LOGICAL_MARGIN: i32 = 24;

/// Logical width / height of the main window, matching `tauri.conf.json`.
pub const DEFAULT_LOGICAL_WIDTH: u32 = 420;
pub const DEFAULT_LOGICAL_HEIGHT: u32 = 92;

/// The usable rectangle on a monitor after the taskbar is subtracted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorWorkArea {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl MonitorWorkArea {
    /// Right edge of the work area in physical pixels.
    pub fn right(&self) -> i32 {
        self.x
            .saturating_add(i32::try_from(self.width).unwrap_or(i32::MAX))
    }

    /// Bottom edge of the work area in physical pixels.
    pub fn bottom(&self) -> i32 {
        self.y
            .saturating_add(i32::try_from(self.height).unwrap_or(i32::MAX))
    }
}

/// Stateless helper. Kept as a struct so tests can construct one
/// trivially and future modules (multi-window, persisted positions)
/// can extend it without changing call sites.
#[derive(Debug, Default, Clone, Copy)]
#[allow(dead_code)]
pub struct WindowPlacementService;

impl WindowPlacementService {
    #[allow(dead_code)]
    pub const fn new() -> Self {
        Self
    }

    /// Compute the bottom-right geometry for `window_size` inside
    /// `work_area`, respecting `margin`.
    pub fn bottom_right(
        work_area: MonitorWorkArea,
        window_size: WindowSize,
        margin: i32,
    ) -> WindowGeometry {
        let width = window_size.width.max(1);
        let height = window_size.height.max(1);
        let right = work_area.right().saturating_sub(margin);
        let bottom = work_area.bottom().saturating_sub(margin);
        let width_i = i32::try_from(width).unwrap_or(i32::MAX);
        let height_i = i32::try_from(height).unwrap_or(i32::MAX);
        let x = right.saturating_sub(width_i).max(work_area.x);
        let y = bottom.saturating_sub(height_i).max(work_area.y);
        WindowGeometry {
            x,
            y,
            width,
            height,
        }
    }
}

/// Logical window size requested by the placement service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSize {
    pub width: u32,
    pub height: u32,
}

impl From<(u32, u32)> for WindowSize {
    fn from((width, height): (u32, u32)) -> Self {
        Self { width, height }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wa(x: i32, y: i32, w: u32, h: u32) -> MonitorWorkArea {
        MonitorWorkArea {
            x,
            y,
            width: w,
            height: h,
        }
    }

    #[test]
    fn bottom_right_with_default_margin() {
        let g = WindowPlacementService::bottom_right(
            wa(0, 0, 1920, 1080),
            (420, 92).into(),
            DEFAULT_LOGICAL_MARGIN,
        );
        // Right edge 1920 - 24 = 1896; x = 1896 - 420 = 1476
        assert_eq!(g.x, 1476);
        // Bottom edge 1080 - 24 = 1056; y = 1056 - 92 = 964
        assert_eq!(g.y, 964);
        assert_eq!(g.width, 420);
        assert_eq!(g.height, 92);
    }

    #[test]
    fn bottom_right_with_negative_origin() {
        // Secondary monitor with negative x.
        let g = WindowPlacementService::bottom_right(
            wa(-1920, 0, 1920, 1080),
            (420, 92).into(),
            DEFAULT_LOGICAL_MARGIN,
        );
        assert_eq!(g.x, -444); // -1920 + 1920 - 24 - 420
        assert_eq!(g.y, 964);
    }

    #[test]
    fn bottom_right_clamps_to_work_area_origin() {
        // Window larger than work area -> clamped to origin.
        let g = WindowPlacementService::bottom_right(
            wa(0, 0, 100, 100),
            (500, 500).into(),
            DEFAULT_LOGICAL_MARGIN,
        );
        assert_eq!(g.x, 0);
        assert_eq!(g.y, 0);
    }

    #[test]
    fn bottom_right_respects_taskbar_inset() {
        // Taskbar takes the bottom 40 px.
        let g = WindowPlacementService::bottom_right(
            wa(0, 0, 1920, 1040),
            (420, 92).into(),
            DEFAULT_LOGICAL_MARGIN,
        );
        assert_eq!(g.x, 1476);
        // Bottom edge of work area is 1040; minus 24 minus 92 = 924.
        assert_eq!(g.y, 924);
    }
}
