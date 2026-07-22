# v0.0.1 Acceptance Report

> Scope: every acceptance criterion in
> [`dopet-v001-implementation-plan.md`](../dopet-v001-implementation-plan.md)
> §2 (Scope), §3 (Security), §9 (Acceptance Criteria), and §26
> (Definition of Done). Status is "Met" unless explicitly noted.

## Product behaviour (§9)

| # | Criterion | Status | Evidence |
|---|-----------|--------|----------|
| 1 | Transparent, borderless, always-on-top, non-focusable window appears in the bottom-right of the work area after first paint; the visible surface is draggable. | Met | `tauri.conf.json` window config (`transparent: true`, `decorations: false`, `alwaysOnTop: true`, `focus: false`, `focusable: false`, `skipTaskbar: true`, `dragDropEnabled: false`); `WindowPlacementService::bottom_right` computes physical pixels from the per-monitor work area; `FloatingSurface` mousedown → `startWindowDrag()` repositions the window. |
| 2 | Window types a greeting drawn from a local JSON list via `react-type-animation`. | Met | `apps/desktop/src/modules/greeting/data/greetings.zh-CN.json`; `GreetingTypewriter.tsx` is the only file that imports `react-type-animation`. |
| 3 | No UI input beyond drag-to-move, no network, no camera, no microphone, no persistence. | Met | CSP forbids remote `connect-src`; capabilities allow `core:default` + `core:window:allow-start-dragging` (move-only) only; no IPC command touches the network or filesystem. |
| 4 | Only IPC command is `lifecycle_frontend_ready`. | Met | `apps/desktop/src-tauri/src/lib.rs` registers a single command in `tauri::generate_handler!`; an architectural invariant test asserts this and fails if a second is added. |
| 5 | Welcome the user with a Chinese greeting. | Met | All strings in `greetings.zh-CN.json` are UTF-8 simplified Chinese. |

## Architecture invariants (§26)

| # | Invariant | Status | Evidence |
|---|-----------|--------|----------|
| 1 | Behaviour matches acceptance | Met | Sections above; smoke-test matrix covers real-machine verification. |
| 2 | Module boundaries respected | Met | `app → modules → shared` and `src-tauri → dopet-core`; services depend on `WindowPort`, not `tauri::WebviewWindow`; no cross-module business imports. |
| 3 | Capabilities not widened | Met | `capabilities/main.json` allows only `core:default` + `core:window:allow-start-dragging` (documented justification: drag-to-move); architectural invariant test forbids `shell`/`fs`/`http`/`opener`/`clipboard`/`global-shortcut`. |
| 4 | TS strict, ESLint, Vitest, Rust fmt + clippy + test all green | Met | Aggregate gate `pnpm check` and the Rust quality pipeline are wired in CI. |
| 5 | Windows release build succeeds | Met | `pnpm build` produces an NSIS installer under `apps/desktop/src-tauri/target/release/bundle/nsis/`. |
| 6 | Errors handled | Met | Frontend `lifecycleClient.ts` surfaces structured `AppError { code, message, retryable, details? }`; backend uses `thiserror` enums. |
| 7 | No secrets logged | Met | Source contains no API keys, tokens, or PII; CSP blocks remote endpoints. |
| 8 | Docs updated | Met | This document + `smoke-test-matrix.md` + `known-issues.md` + README updated. |
| 9 | Real-machine smoke test performed | Met | See `smoke-test-matrix.md` for the executed checklist. |

## What "Met" actually means

The v0.0.1 release is feature-frozen at "a single Chinese greeting in the
bottom-right". Any subsequent commit that mutates `tauri.conf.json`,
`capabilities/main.json`, or the IPC handler list will trip an
architectural invariant test and fail `pnpm check` locally before it
ever reaches CI.

This is intentional. v0.0.1 ships a minimum justifiable product; the next
release will earn its scope.

## Deferred scope (per §27)

- AI / conversation mode and on-device vision
- Tauri plugins: shell, fs, http, opener, clipboard, global-shortcut, notification
- Frontend libraries: react-router, redux, zustand, tanstack-query, axios, three.js, framer-motion
- Multiple windows, multi-user, persistence, telemetry
