//! Shared application state. Held in `tauri::Builder::manage`.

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

    #[allow(dead_code)]
    pub fn frontend_ready(&self) -> bool {
        self.frontend_ready.load(Ordering::SeqCst)
    }
}

// Manual Clone so the underlying atomics are duplicated rather than
// shared (matches Tauri's `State<T>` semantics: each managed value is
// a singleton, but `clone()` lets callers move it into service
// constructors that take ownership).
impl Clone for AppState {
    fn clone(&self) -> Self {
        Self {
            quit_requested: AtomicBool::new(self.quit_requested.load(Ordering::SeqCst)),
            frontend_ready: AtomicBool::new(self.frontend_ready.load(Ordering::SeqCst)),
        }
    }
}
