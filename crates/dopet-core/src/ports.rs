//! Port traits that adapters must implement.
//!
//! Adding new behavior in a feature module means adding a trait here and
//! a concrete adapter in `apps/desktop/src-tauri`. Business code then
//! depends on the trait, not on Tauri or Win32.

pub mod window;

pub use window::{WindowGeometry, WindowPort, WindowVisibility};
