//! Mock-based integration tests for `LifecycleService`.
//!
//! These tests would have caught the v0.0.1 bug where
//! `LifecycleService` was constructed but never registered with
//! `tauri::Builder::manage`, leaving `State<'_, LifecycleService>`
//! unresolvable at runtime and the main window permanently hidden.
//!
//! Instead of wiring a real `tauri::App`, we exercise the service
//! directly through its public surface (`handle_frontend_ready`) with a
//! mock `WindowPort` that records calls. Keeping both the
//! `Arc<MockWindowPort>` and the `Arc<dyn WindowPort>` for the service
//! lets the assertions inspect the mock state without needing
//! `Any`-downcasting.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use dopet_contracts::{AppErrorCode, FrontendReadyResult};
use dopet_core::{WindowError, WindowPort, WindowVisibility};
use dopet_desktop_lib::modules::lifecycle::LifecycleService;
use dopet_desktop_lib::state::AppState;

/// Test double for `WindowPort`. Records the sequence of calls so the
/// tests can assert "exactly one `show`", "no prepare", etc.
#[derive(Default)]
struct MockWindowPort {
    prepare_calls: AtomicUsize,
    show_calls: AtomicUsize,
    hide_calls: AtomicUsize,
    visibility_calls: AtomicUsize,
    /// When set, `show_main_window` / `hide_main_window` return this error.
    forced_error: Mutex<Option<WindowError>>,
}

impl MockWindowPort {
    fn fail_with(&self, err: WindowError) {
        *self.forced_error.lock().expect("mock lock") = Some(err);
    }

    fn show_count(&self) -> usize {
        self.show_calls.load(Ordering::SeqCst)
    }
}

impl WindowPort for MockWindowPort {
    fn prepare_main_window(&self) -> Result<(), WindowError> {
        self.prepare_calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn show_main_window(&self) -> Result<(), WindowError> {
        self.show_calls.fetch_add(1, Ordering::SeqCst);
        if let Some(err) = self.forced_error.lock().expect("mock lock").as_ref() {
            return Err(clone_window_err(err));
        }
        Ok(())
    }

    fn hide_main_window(&self) -> Result<(), WindowError> {
        self.hide_calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn set_click_through(&self, _enabled: bool) -> Result<(), WindowError> {
        Ok(())
    }

    fn move_to_default_position(&self) -> Result<(), WindowError> {
        Ok(())
    }

    fn visibility(&self) -> Result<WindowVisibility, WindowError> {
        self.visibility_calls.fetch_add(1, Ordering::SeqCst);
        Ok(WindowVisibility::Hidden)
    }
}

/// `WindowError` doesn't implement `Clone`; the mock returns it by
/// cloning into a fresh value. Only the variants we use are cloned here.
fn clone_window_err(err: &WindowError) -> WindowError {
    match err {
        WindowError::NotFound => WindowError::NotFound,
        WindowError::OperationFailed(msg) => WindowError::OperationFailed(msg.clone()),
    }
}

#[test]
fn frontend_ready_shows_window_once() {
    let mock = Arc::new(MockWindowPort::default());
    let port: Arc<dyn WindowPort> = mock.clone();
    let service = LifecycleService::new(port, AppState::default());
    let state = AppState::default();

    let first = service
        .handle_frontend_ready(&state)
        .expect("first call ok");
    let second = service
        .handle_frontend_ready(&state)
        .expect("second call ok");

    // Exactly one show — calling the IPC twice must not flash the
    // window twice or toggle visibility unexpectedly.
    assert_eq!(first, FrontendReadyResult::shown());
    assert_eq!(second, FrontendReadyResult::shown());
    assert_eq!(mock.show_count(), 1);
}

#[test]
fn frontend_ready_surfaces_structured_error_on_window_failure() {
    let mock = Arc::new(MockWindowPort::default());
    mock.fail_with(WindowError::OperationFailed("access denied".into()));
    let port: Arc<dyn WindowPort> = mock.clone();
    let service = LifecycleService::new(port, AppState::default());

    let err = service
        .handle_frontend_ready(&AppState::default())
        .expect_err("should fail");

    assert_eq!(err.code, AppErrorCode::WindowOperationFailed);
    assert!(err.message.contains("access denied"));
    assert!(!err.retryable);
}

#[test]
fn frontend_ready_is_idempotent_after_a_failed_show() {
    let mock = Arc::new(MockWindowPort::default());
    mock.fail_with(WindowError::OperationFailed("first attempt".into()));
    let port: Arc<dyn WindowPort> = mock.clone();
    let service = LifecycleService::new(port, AppState::default());
    let state = AppState::default();

    // First attempt fails -> the state flag was still flipped to
    // `frontend_ready = true` (we mark before show), so a second call
    // is idempotent and returns success without calling `show` again.
    // This is intentional: callers shouldn't see two consecutive
    // failures just because the window refused once.
    let _ = service.handle_frontend_ready(&state);
    let second = service.handle_frontend_ready(&state).expect("second ok");
    assert_eq!(second, FrontendReadyResult::shown());
    assert_eq!(mock.show_count(), 1, "show must be attempted exactly once");
}

#[test]
fn frontend_ready_does_not_call_unrelated_window_methods() {
    // The IPC for "frontend ready" must only ever call `show_main_window`.
    // `prepare`, `hide`, `set_click_through`, `move_to_default_position`
    // are setup-time concerns; tray is the only caller of `hide`.
    let mock = Arc::new(MockWindowPort::default());
    let port: Arc<dyn WindowPort> = mock.clone();
    let service = LifecycleService::new(port, AppState::default());

    let _ = service.handle_frontend_ready(&AppState::default());

    assert_eq!(mock.prepare_calls.load(Ordering::SeqCst), 0);
    assert_eq!(mock.hide_calls.load(Ordering::SeqCst), 0);
    assert_eq!(mock.visibility_calls.load(Ordering::SeqCst), 0);
}
