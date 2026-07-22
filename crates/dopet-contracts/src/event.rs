//! Backend event names. v0.0.1 emits no events; reserved for future use.

/// Reserved namespace for backend events. Future event names follow
/// `dopet://<module>/<event>` (e.g. `dopet://network/status-changed`).
pub const EVENT_NAMESPACE: &str = "dopet";
