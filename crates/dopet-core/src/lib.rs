//! Framework-agnostic domain logic and port traits.
//!
//! `dopet-core` must not depend on `tauri`, Win32, or any vendor SDK.
//! Adapters live in `apps/desktop/src-tauri` and call into the port
//! traits defined here.

#![forbid(unsafe_code)]

pub mod error;
pub mod ports;

pub use error::{CoreError, WindowError};
pub use ports::{WindowGeometry, WindowPort, WindowVisibility};
