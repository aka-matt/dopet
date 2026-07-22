# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What dopet is

`dopet` v0.0.1 is a Windows desktop overlay app. It shows a transparent, borderless, always-on-top, non-focusable window in the bottom-right of the work area that types a greeting from a local JSON list. The user can reposition the window by dragging the visible surface; other than that it has no UI input, no network, no camera, no microphone, no persistence. v0.0.1's only IPC command is `lifecycle_frontend_ready`. The full product definition and acceptance criteria live in `dopet-v001-implementation-plan.md` (sections 2, 3, 9); treat that file as the source of truth for what is and isn't in scope.

## Toolchain prerequisites (Windows)

- Windows 10 1803+ with Microsoft C++ Build Tools ("Desktop development with C++" workload)
- Microsoft Edge WebView2 Runtime
- Rust stable MSVC (`stable-msvc` toolchain)
- Node.js current LTS
- pnpm

`rust-toolchain.toml` pins `channel = "stable"`, `profile = "minimal"`, `components = ["rustfmt", "clippy"]`. The workspace root `package.json` must set `packageManager` to the pnpm version used at init. Both `pnpm-lock.yaml` and `Cargo.lock` are committed.

## Common commands

Run from the repo root. Workspace structure: `apps/desktop` (Tauri app), `packages/*` (TS), `crates/*` (Rust).

```powershell
# dev (hot-reloading Tauri window)
pnpm dev

# release build (produces NSIS installer under apps/desktop/src-tauri/target)
pnpm build

# aggregate gate (lint + typecheck + test)
pnpm check

# individual
pnpm lint            # pnpm -r lint
pnpm typecheck       # pnpm -r typecheck
pnpm test            # pnpm -r test
pnpm --filter @dopet/desktop test                # tests in the desktop app only
pnpm --filter @dopet/desktop dev                 # same as pnpm dev but explicit
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Anything required to merge or land must pass `pnpm check`, `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo test --workspace`, and a Windows `pnpm build`.

## Repository layout (once scaffolded)

```
apps/desktop/                runnable Tauri product
  src/app/                   composition root (App.tsx, bootstrap.ts, styles)
  src/modules/greeting/      greeting feature (data, domain, hooks, GreetingTypewriter)
  src/modules/window-shell/  FloatingSurface presentation primitive
  src/platform/tauri/        invoke/window/lifecycle clients — only place that touches @tauri-apps/api
  src/shared/                config, errors, types, utils, test helpers
  src-tauri/
    src/main.rs              minimal: calls dopet_desktop_lib::run()
    src/lib.rs               Tauri composition root (setup, invoke_handler, plugin init)
    src/bootstrap/           plugin + state wiring
    src/commands/            IPC command handlers
    src/modules/{window,lifecycle,tray}/   business modules with Port traits
    src/platform/windows/    only place Win32 / WebView2-specific code lives
    tauri.conf.json          cross-platform config
    tauri.windows.conf.json  Windows-only bundle settings (must NOT redefine app.windows — RFC 7386 array-replace strips base window flags)
    capabilities/main.json   minimal capability set for the "main" window
packages/contracts/          TS DTOs shared between frontend and Rust (events.ts, commands.ts)
packages/config/             shared eslint, typescript, prettier configs
crates/dopet-core/           pure-Rust domain + port traits (no tauri/win32 deps)
crates/dopet-contracts/      Rust-side DTOs mirroring packages/contracts
```

## Module dependency rules (enforced, not suggestions)

Allowed edges:

```
app -> modules -> shared
app -> platform
modules -> shared
platform -> packages/contracts
src-tauri -> crates/dopet-core
src-tauri -> crates/dopet-contracts
src-tauri/platform/windows -> Win32 / WebView2
```

Forbidden edges:

- `shared -> modules`, `greeting -> tray` (modules must not depend on each other except through shared contracts)
- `dopet-core -> tauri`, `dopet-core -> Win32` (keep ports framework-agnostic)
- React components calling `invoke(...)` directly — every Tauri call goes through `src/platform/tauri/*Client.ts`
- Business modules reading `process.env` or `window.__TAURI__`
- `#[cfg(target_os = "windows")]` scattered through business code — collect platform gates in `src-tauri/src/platform/windows/`

## Frontend rules worth remembering

- `App.tsx` only composes modules — no greeting logic, no Tauri calls, no platform branching.
- `selectRandomGreeting(greetings, random = Math.random)` returns the fallback string when the list is empty; it must never return `undefined`. Tests must cover empty list, single element, `random() ≈ 0`, `random() ≈ 1`.
- Only `GreetingTypewriter.tsx` may import `react-type-animation`. Pass `wrapper="span"`, `cursor={true}`, `repeat={0}`, `speed={55}`. The library memoizes internally, so to swap greeting text later either change `key` on `TypeAnimation` or replace the wrapper with a hand-rolled typewriter.
- Greeting strings live in `apps/desktop/src/modules/greeting/data/greetings.zh-CN.json` (UTF-8, no HTML, no remote fetching, locale-tagged filenames for future i18n).
- `main.tsx` calls `bootstrap()` → installs global error handlers → renders `<App/>`. `App`'s mount effect (guaranteed to run after React's first commit — a bare `requestAnimationFrame` after `render()` is not) defers one animation frame, then `notifyFrontendReadySafely()` invokes `lifecycle_frontend_ready` with a bounded retry so Rust shows the window with content on screen (prevents white flash on transparent windows). Rust commits its ready flag only after a successful `show()`, so retries and StrictMode double effects are safe.
- Root CSS: `html/body/#root` full size, `overflow: hidden`, `background: transparent`, `user-select: none`, no focus outlines (the window is non-focusable).
- No router, no Redux, no Zustand in v0.0.1. Local React state only.

## Rust rules worth remembering

- `main.rs` is just `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] fn main() { dopet_desktop_lib::run() }`.
- `lib.rs` builds the Tauri `Builder`, calls `bootstrap::configure`, registers the `frontend_ready` command, and runs. No business logic.
- The window module owns `WindowPort` (cross-platform trait). v0.0.1 implements: `prepare_main_window`, `show_main_window`, `hide_main_window`, `set_click_through`, `move_to_default_position`.
- Click-through stays **off** so the surface is draggable: `FloatingSurface` handles `mousedown` → `startWindowDrag()` (`platform/tauri/windowClient.ts`) → `getCurrentWindow().startDragging()`, which needs the `core:window:allow-start-dragging` capability. Toggling click-through (`set_click_through`) remains Rust-only — never expose it as a Tauri command or capability, so a buggy frontend cannot trap the desktop. `dragDropEnabled` is `false` in window config so WebView2's native drag doesn't compete with the window drag.
- Default position is bottom-right of the work area, 24 logical px from the right and bottom edges, accounting for DPI / multi-monitor / taskbar placement. Calculation lives in `WindowPlacementService`, never in `lib.rs` or tray callbacks.
- v0.0.1 errors must be structured enums (`thiserror`) serialized as `{ code, message, retryable, details? }`. User-facing text is separated from error codes.
- No `unwrap()`/`expect()` in business paths; only the composition root may `expect` on init failures.
- Capabilities: only grant what the "main" window actually uses. v0.0.1 capabilities must not include `shell`, `fs`, `http`, `opener`, `clipboard`, or `global-shortcut`. DevTools must be disabled in production builds.
- Starting CSP: `default-src 'self'; img-src 'self' asset: http://asset.localhost; style-src 'self' 'unsafe-inline'; font-src 'self'; connect-src 'self'; media-src 'self'; object-src 'none'; frame-src 'none'; base-uri 'self'; form-action 'none';` — do not pre-add AI/API hostnames.

## IPC conventions

- Command names: `<module>_<action>` snake_case (e.g. `lifecycle_frontend_ready`, `window_set_interaction_mode`, `ai_start_conversation`).
- Event names: `dopet://<module>/<event>` (e.g. `dopet://network/status-changed`, `dopet://ai/token`).
- DTOs are defined in `packages/contracts` (TS) and `crates/dopet-contracts` (Rust); never leak Win32, Tauri, reqwest, or vendor SDK types across the boundary.
- High-frequency media frames do not travel as JSON IPC.

## Phased plan (from `dopet-v001-implementation-plan.md` §22)

0. Repo + toolchain (scaffold, move to `apps/desktop`, workspace, `rust-toolchain.toml`, README)
1. Module skeletons (`app`, `modules/greeting`, `modules/window-shell`, `platform/tauri`, Rust `window`/`lifecycle`/`tray`, dependency rules)
2. Greeting feature (JSON, selector, typewriter wrapper, styles, unit tests)
3. Desktop window (transparent, no-decorations, always-on-top, draggable surface, non-focusable, default placement, multi-DPI)
4. Tray + lifecycle (tray icon, show/hide, quit, close-to-hide, no-console release build)
5. Quality + release (test matrix, CI, NSIS, README, v0.0.1 acceptance report)

Each agent/branch should edit only the module(s) it owns; never widen scope to other modules, the workspace, or lockfiles without an approved task.

## Coding-agent rules (from §23)

- Do not modify files outside the allowed scope of the task card.
- Do not add dependencies (especially: no zustand, redux, react-router, axios, tanstack-query, three.js, framer-motion, or any `tauri-plugin-*` listed as deferred in §27).
- Do not edit lockfiles unless adding an approved dependency.
- New Tauri permissions require a written justification in the change.
- Windows-only code goes in `src-tauri/src/platform/windows/` only.
- Public contracts in `packages/contracts` or `crates/dopet-contracts` must be updated on both sides in the same change.
- No `fetch` to external domains from UI components; no `dangerouslySetInnerHTML` for AI output.
- Never log secrets, tokens, authorization headers, camera/mic frames, or user keystrokes.
- Definition of Done (from §26) is the merge gate: behaviour matches acceptance, module boundaries respected, capabilities not widened, TS strict / ESLint / Vitest / Rust fmt + clippy + test all green, Windows release build succeeds, errors handled, no secrets, docs updated, real-machine smoke test performed.

## Reference

- `dopet-v001-implementation-plan.md` — authoritative product/architecture/spec document. When this file and the plan disagree, the plan wins; update this file afterward.