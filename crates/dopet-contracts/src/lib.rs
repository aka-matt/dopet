//! Pure Rust DTOs mirroring `@dopet/contracts` on the TypeScript side.
//!
//! Kept free of any Tauri, Win32, or vendor SDK types so it can be shared
//! across adapters without leaking platform details.

pub mod command;
pub mod error;
pub mod event;

pub use command::{FrontendReadyResult, FRONTEND_READY_COMMAND};
pub use error::{AppError, AppErrorCode};
