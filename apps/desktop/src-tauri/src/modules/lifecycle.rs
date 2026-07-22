//! Lifecycle service: owns the transition from "configured" to "visible"
//! and the close-to-hide policy.

pub mod service;

pub use service::LifecycleService;
