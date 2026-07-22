//! Reserved for plugin registration. v0.0.1 enables only the built-in
//! core API (`core:default`); plugins are added one at a time with a
//! written capability justification per §27 of the implementation plan.

use tauri::App;

/// Reserved hook. Future plugins (e.g. notifications) will be registered
/// here once they have an explicit capability and threat-model write-up.
#[allow(dead_code)]
pub fn register(_app: &mut App) {
    // Intentionally empty in v0.0.1.
}
