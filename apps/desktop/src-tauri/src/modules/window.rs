//! Window service: Tauri-backed implementation of `WindowPort` plus a
//! placement service that respects Windows work area + DPI.

pub mod placement;
pub mod service;

pub use placement::MonitorWorkArea;
pub use service::WindowService;
