//! Cross-platform window port.
//!
//! v0.0.1 implements the minimum surface required to:
//! 1. Prepare the main window after Rust setup (cursor events enabled
//!    so the surface is draggable, resolve default position).
//! 2. Show / hide the window without leaking Tauri handles.
//! 3. Toggle click-through should the interaction model change later.

use crate::error::WindowError;

/// Visibility state of the main window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowVisibility {
    Hidden,
    Shown,
}

/// Window geometry in physical pixels (as reported by the platform).
///
/// The placement service is responsible for translating between logical
/// and physical pixels and for respecting the work area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowGeometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Port the window service uses to talk to the underlying windowing API.
///
/// `Send + Sync` is required so the trait can be used as
/// `Arc<dyn WindowPort>` from services managed by Tauri (which requires
/// `Send + Sync + 'static`). Without these supertraits, the lifecycle
/// and tray services couldn't share a single window reference.
#[allow(clippy::missing_errors_doc)]
pub trait WindowPort: Send + Sync {
    /// Locate the main window, apply the initial cursor-event policy,
    /// and move it to its default position. Must be idempotent.
    ///
    /// # Errors
    ///
    /// Returns `WindowError::OperationFailed` when the platform call to
    /// apply the cursor-event policy fails (e.g. the window handle is
    /// no longer valid).
    fn prepare_main_window(&self) -> Result<(), WindowError>;

    /// Show the main window. Called after the frontend signals ready.
    ///
    /// # Errors
    ///
    /// Returns `WindowError::OperationFailed` when the platform refuses
    /// to reveal the window (e.g. permissions on a locked-down session).
    fn show_main_window(&self) -> Result<(), WindowError>;

    /// Hide the main window without exiting the process.
    ///
    /// # Errors
    ///
    /// Returns `WindowError::OperationFailed` when the platform refuses
    /// to hide the window.
    fn hide_main_window(&self) -> Result<(), WindowError>;

    /// Toggle click-through. v0.0.1 keeps it off so the visible surface
    /// can be dragged, and never exposes the toggle to the frontend;
    /// future interaction modes will drive it from Rust only.
    ///
    /// # Errors
    ///
    /// Returns `WindowError::OperationFailed` when the platform call to
    /// flip cursor-event ignoring fails.
    fn set_click_through(&self, enabled: bool) -> Result<(), WindowError>;

    /// Compute the default bottom-right position and apply it.
    ///
    /// # Errors
    ///
    /// Returns `WindowError::NotFound` if no monitor is currently
    /// available, or `WindowError::OperationFailed` when the platform
    /// rejects the position / size update.
    fn move_to_default_position(&self) -> Result<(), WindowError>;

    /// Report current visibility (used for tray show/hide toggling).
    ///
    /// # Errors
    ///
    /// Returns `WindowError::OperationFailed` when the platform cannot
    /// report visibility (e.g. the window has been destroyed).
    fn visibility(&self) -> Result<WindowVisibility, WindowError>;
}
