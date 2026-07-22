//! Shared application state. Held in `tauri::Builder::manage` inside an
//! `Arc`, and every consumer (lifecycle command, tray service, window
//! event handler) shares that single `Arc<AppState>` — never a by-value
//! copy. The atomics must stay shared so `quit_requested` written by
//! the tray is observed by the close-to-hide policy.

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub struct AppState {
    /// Set to `true` when the user picks "Quit" from the tray so that the
    /// next close request is allowed to actually exit the process.
    quit_requested: AtomicBool,
    /// Set to `true` after the frontend has signalled it has painted the
    /// first frame and the main window has been shown.
    frontend_ready: AtomicBool,
}

impl AppState {
    pub fn request_quit(&self) {
        self.quit_requested.store(true, Ordering::SeqCst);
    }

    pub fn quit_requested(&self) -> bool {
        self.quit_requested.load(Ordering::SeqCst)
    }

    pub fn mark_frontend_ready(&self) -> bool {
        // Returns true only on the first transition.
        self.frontend_ready
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    pub fn frontend_ready(&self) -> bool {
        self.frontend_ready.load(Ordering::SeqCst)
    }
}
