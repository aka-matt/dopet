//! Bottom-right default position with DPI / multi-monitor / taskbar
//! awareness. Pure logic — no Tauri handles — so it is unit-testable.
//!
//! All input geometry (work area, output geometry) is in **physical
//! pixels**. Window size and margin are **logical**; the service
//! converts them using `scale_factor` before placement.

use dopet_core::WindowGeometry;

/// Logical right / bottom margin from the work area, in logical px.
pub const DEFAULT_LOGICAL_MARGIN: i32 = 24;

/// Logical width / height of the main window, matching `tauri.conf.json`.
pub const DEFAULT_LOGICAL_WIDTH: u32 = 420;
pub const DEFAULT_LOGICAL_HEIGHT: u32 = 92;

/// The usable rectangle on a monitor after the taskbar is subtracted.
/// All values are physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorWorkArea {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl MonitorWorkArea {
    /// Right edge of the work area in physical pixels.
    #[must_use]
    pub fn right(&self) -> i32 {
        self.x
            .saturating_add(i32::try_from(self.width).unwrap_or(i32::MAX))
    }

    /// Bottom edge of the work area in physical pixels.
    #[must_use]
    pub fn bottom(&self) -> i32 {
        self.y
            .saturating_add(i32::try_from(self.height).unwrap_or(i32::MAX))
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

/// Stateless helper. Kept as a struct so tests can construct one
/// trivially and future modules (multi-window, persisted positions)
/// can extend it without changing call sites.
#[derive(Debug, Default, Clone, Copy)]
#[allow(dead_code)]
pub struct WindowPlacementService;

impl WindowPlacementService {
    #[allow(dead_code)]
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Compute the bottom-right geometry for `logical_size` inside
    /// `work_area`, respecting `logical_margin`. `scale_factor`
    /// converts the logical inputs to physical pixels before placement
    /// (e.g. 1.5 on a 150% DPI monitor, 1.25 on 125%).
    ///
    /// Output is always physical pixels to match `WebviewWindow::set_*`.
    #[must_use]
    pub fn bottom_right(
        work_area: MonitorWorkArea,
        logical_size: WindowSize,
        logical_margin: i32,
        scale_factor: f64,
    ) -> WindowGeometry {
        // A non-finite or non-positive scale factor would make placement
        // collapse to zero. Fall back to identity (1.0) so the window
        // still appears rather than disappearing off the edge.
        let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };

        let physical_margin = logical_to_physical_i32(logical_margin, scale);
        let physical_width = logical_to_physical_u32(logical_size.width.max(1), scale);
        let physical_height = logical_to_physical_u32(logical_size.height.max(1), scale);

        let width_i = i32::try_from(physical_width).unwrap_or(i32::MAX);
        let height_i = i32::try_from(physical_height).unwrap_or(i32::MAX);

        let right = work_area.right().saturating_sub(physical_margin);
        let bottom = work_area.bottom().saturating_sub(physical_margin);
        let x = right.saturating_sub(width_i).max(work_area.x);
        let y = bottom.saturating_sub(height_i).max(work_area.y);

        WindowGeometry {
            x,
            y,
            width: physical_width,
            height: physical_height,
        }
    }
}

/// Logical px → physical px (round to nearest; clamp to non-negative).
fn logical_to_physical_u32(logical: u32, scale: f64) -> u32 {
    let v = f64::from(logical) * scale;
    if !v.is_finite() || v <= 0.0 {
        return logical.max(1);
    }
    let rounded = v.round();
    if rounded > f64::from(u32::MAX) {
        u32::MAX
    } else {
        // SAFETY: `rounded` was just bounded to `<= f64::from(u32::MAX)`,
        // and the prior `is_finite` / non-positive check ensured the
        // value cannot be negative — so the `as u32` truncation is
        // exact.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let truncated = rounded as u32;
        truncated
    }
}

fn logical_to_physical_i32(logical: i32, scale: f64) -> i32 {
    let v = f64::from(logical) * scale;
    if !v.is_finite() || v <= 0.0 {
        return logical.max(0);
    }
    let rounded = v.round();
    if rounded > f64::from(i32::MAX) {
        i32::MAX
    } else if rounded < f64::from(i32::MIN) {
        i32::MIN
    } else {
        // SAFETY: `rounded` was just bounded to `[i32::MIN, i32::MAX]`.
        #[allow(clippy::cast_possible_truncation)]
        let truncated = rounded as i32;
        truncated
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
    fn bottom_right_with_default_margin_100pct() {
        let g = WindowPlacementService::bottom_right(
            wa(0, 0, 1920, 1080),
            (420, 92).into(),
            DEFAULT_LOGICAL_MARGIN,
            1.0,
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
            1.0,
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
            1.0,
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
            1.0,
        );
        assert_eq!(g.x, 1476);
        // Bottom edge of work area is 1040; minus 24 minus 92 = 924.
        assert_eq!(g.y, 924);
    }

    #[test]
    fn bottom_right_scales_logical_to_physical_at_125pct() {
        // 125% scaling: logical 420 -> physical 525; logical 24 -> physical 30.
        let g = WindowPlacementService::bottom_right(
            wa(0, 0, 1920, 1080),
            (420, 92).into(),
            DEFAULT_LOGICAL_MARGIN,
            1.25,
        );
        // x = 1920 - 30 - 525 = 1365
        assert_eq!(g.x, 1365);
        // y = 1080 - 30 - 115 = 935 (92 * 1.25 = 115)
        assert_eq!(g.y, 935);
        assert_eq!(g.width, 525);
        assert_eq!(g.height, 115);
    }

    #[test]
    fn bottom_right_scales_logical_to_physical_at_150pct() {
        // 150% scaling: logical 420 -> physical 630; logical 24 -> physical 36.
        let g = WindowPlacementService::bottom_right(
            wa(0, 0, 1920, 1080),
            (420, 92).into(),
            DEFAULT_LOGICAL_MARGIN,
            1.5,
        );
        // x = 1920 - 36 - 630 = 1254
        assert_eq!(g.x, 1254);
        // y = 1080 - 36 - 138 = 906 (92 * 1.5 = 138)
        assert_eq!(g.y, 906);
        assert_eq!(g.width, 630);
        assert_eq!(g.height, 138);
    }

    #[test]
    fn bottom_right_falls_back_to_identity_scale_for_invalid_input() {
        // NaN / zero / negative scale must not collapse the window.
        let g = WindowPlacementService::bottom_right(
            wa(0, 0, 1920, 1080),
            (420, 92).into(),
            DEFAULT_LOGICAL_MARGIN,
            f64::NAN,
        );
        // Same as the 100% case.
        assert_eq!(g.x, 1476);
        assert_eq!(g.y, 964);
        assert_eq!(g.width, 420);
        assert_eq!(g.height, 92);
    }
}
