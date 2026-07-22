//! Architectural invariant tests for v0.0.1.
//!
//! These tests fail if anyone drifts from the contract documented in
//! `dopet-v001-implementation-plan.md` §2/§3/§9/§26/§27:
//! - exactly one IPC command is registered
//! - the capability allowlist is `core:default` plus the documented
//!   `core:window:allow-start-dragging` (surface drag-to-move) only
//! - the CSP string equals the plan's starting CSP exactly
//! - no forbidden Tauri plugins are enabled
//! - `devtools` is explicitly disabled in window config
//! - the platform config never redefines `app/windows` (would strip
//!   the main window's flags via RFC 7386 array replacement)
//! - the `withGlobalTauri` flag is `false`
//!
//! If you intentionally change any of these, update both the test and
//! the plan document.

use std::fs;
use std::path::{Path, PathBuf};

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read_file(rel: &str) -> String {
    let path = manifest_dir().join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

#[test]
fn exactly_one_ipc_command_is_registered() {
    let lib_rs = read_file("src/lib.rs");
    // The `tauri::generate_handler!` macro lists every command.
    // v0.0.1 must have exactly one — `commands::lifecycle::frontend_ready`.
    let invoke_block = lib_rs
        .split("tauri::generate_handler!")
        .nth(1)
        .expect("tauri::generate_handler! not found in lib.rs")
        .split(']')
        .next()
        .expect("closing bracket not found");
    let commands: Vec<&str> = invoke_block
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .filter(|l| l.contains("::"))
        .collect();
    assert_eq!(
        commands.len(),
        1,
        "v0.0.1 must register exactly one IPC command; found: {commands:?}"
    );
    assert!(
        commands[0].contains("lifecycle::frontend_ready"),
        "unexpected command: {}",
        commands[0]
    );
}

#[test]
fn capabilities_allowlist_is_minimal() {
    let raw = read_file("capabilities/main.json");
    let value: serde_json::Value =
        serde_json::from_str(&raw).expect("capabilities/main.json is valid JSON");

    let permissions = value
        .get("permissions")
        .and_then(|v| v.as_array())
        .expect("capabilities/main.json has a permissions array");

    // `core:window:allow-start-dragging` justification: the user
    // repositions the overlay by dragging the visible surface
    // (frontend mousedown -> `startDragging`). It only moves the
    // window; it cannot resize, close, create, or focus anything.
    let allowed = ["core:default", "core:window:allow-start-dragging"];
    let forbidden = [
        "shell",
        "fs",
        "http",
        "opener",
        "clipboard",
        "global-shortcut",
    ];

    for perm in permissions {
        let perm_str = perm.as_str().expect("permission entries are strings");
        assert!(
            allowed.contains(&perm_str),
            "v0.0.1 forbids permission `{perm_str}`; allowed: {allowed:?}"
        );
        for f in forbidden {
            assert!(
                !perm_str.starts_with(f),
                "forbidden permission `{perm_str}` is enabled (matches plugin `{f}`)"
            );
        }
    }
}

#[test]
fn csp_equals_plan_starting_policy() {
    let raw = read_file("tauri.conf.json");
    let value: serde_json::Value =
        serde_json::from_str(&raw).expect("tauri.conf.json is valid JSON");

    let csp = value
        .pointer("/app/security/csp")
        .and_then(|v| v.as_str())
        .expect("app.security.csp must be a string");

    // Copy-paste from `dopet-v001-implementation-plan.md` §3.1.
    let expected = "default-src 'self'; img-src 'self' asset: http://asset.localhost; style-src 'self' 'unsafe-inline'; font-src 'self'; connect-src 'self'; media-src 'self'; object-src 'none'; frame-src 'none'; base-uri 'self'; form-action 'none';";
    assert_eq!(
        csp, expected,
        "CSP must equal the plan's starting policy exactly"
    );
}

#[test]
fn with_global_tauri_is_false() {
    let raw = read_file("tauri.conf.json");
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let flag = value
        .pointer("/app/withGlobalTauri")
        .and_then(serde_json::Value::as_bool)
        .expect("app.withGlobalTauri must be a bool");
    assert!(!flag, "withGlobalTauri must be false in v0.0.1");
}

#[test]
fn platform_windows_config_does_not_override_main_window() {
    // `tauri.windows.conf.json` is JSON Merge Patch (RFC 7386) merged
    // over `tauri.conf.json`. Arrays are *replaced*, not element-merged,
    // so if `app.windows` appeared here it would silently strip every
    // per-window flag (decorations, skipTaskbar, alwaysOnTop, visible,
    // transparent, ...) from the main window on Windows — turning the
    // overlay into a normal titled taskbar window. Platform-specific
    // window needs must live in the base config's window object
    // instead (e.g. `additionalBrowserArgs`, which is a no-op on
    // non-Windows). `prepare_main_window` also enforces the flags from
    // Rust as a defence in depth.
    let raw = read_file("tauri.windows.conf.json");
    let value: serde_json::Value =
        serde_json::from_str(&raw).expect("tauri.windows.conf.json is valid JSON");
    assert!(
        value.pointer("/app/windows").is_none(),
        "tauri.windows.conf.json must not define app/windows — the array \
         is replaced (RFC 7386) and would silently strip the main window's flags"
    );
}

#[test]
fn devtools_is_disabled_in_window_config() {
    let raw = read_file("tauri.conf.json");
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let devtools = value
        .pointer("/app/windows/0/devtools")
        .and_then(serde_json::Value::as_bool);
    assert_eq!(
        devtools,
        Some(false),
        "main window must declare devtools: false explicitly"
    );
}

#[test]
fn no_forbidden_tauri_plugins_in_dependencies() {
    let raw = read_file("Cargo.toml");
    // The desktop crate's `[dependencies]` lists every Tauri feature we
    // opt into. v0.0.1 is restricted to `tray-icon` and `image-png`
    // (the latter required to decode the tray PNG into an HICON).
    let desktop_section = raw
        .split("[dependencies]")
        .nth(1)
        .expect("desktop Cargo.toml has [dependencies]")
        .split('[')
        .next()
        .expect("desktop Cargo.toml [dependencies] is followed by another section");

    let forbidden_features = [
        "shell",
        "fs",
        "http",
        "opener",
        "clipboard",
        "global-shortcut",
        "notification",
    ];
    for feat in forbidden_features {
        let quoted = format!("\"{feat}\"");
        assert!(
            !desktop_section.contains(&quoted),
            "forbidden Tauri feature `{feat}` is enabled in the desktop crate"
        );
    }
}

#[test]
fn package_identifier_is_windows_safe() {
    // RFC 2606 reserves `.app` for testing; Apple also reserves it.
    // v0.0.1 must use a non-reserved suffix to avoid future cross-
    // platform collisions.
    let raw = read_file("tauri.conf.json");
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let identifier = value
        .get("identifier")
        .and_then(|v| v.as_str())
        .expect("identifier is a string");
    assert!(
        !Path::new(identifier)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("app")),
        "package identifier must not end with the reserved `.app` suffix (got `{identifier}`)"
    );
    assert!(identifier.starts_with("com.dopet."));
}

#[test]
fn release_profile_lives_at_workspace_root() {
    // Cargo silently ignores `[profile.release]` in non-root workspace
    // members, which is the bug we fixed in review Minor #1.
    let desktop_raw = read_file("Cargo.toml");
    assert!(
        !desktop_raw.contains("[profile.release]"),
        "[profile.release] must not be in apps/desktop/src-tauri/Cargo.toml"
    );

    let root_raw = read_file("../../../Cargo.toml");
    assert!(
        root_raw.contains("[profile.release]"),
        "[profile.release] must live at the workspace root"
    );
}
