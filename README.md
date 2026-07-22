# dopet

`dopet` v0.0.1 is a small Windows desktop overlay. It renders a single
greeting from a local list with a typewriter animation, in a transparent,
borderless, always-on-top, non-focusable window that
sits in the bottom-right of the work area. You can drag the visible
surface to reposition it; beyond that it does not accept input,
make network calls, persist data, or touch the camera or microphone.

The product, architecture, and acceptance criteria are documented in
[`dopet-v001-implementation-plan.md`](./dopet-v001-implementation-plan.md).
When this README and the plan disagree, the plan wins.

## Requirements

- Windows 10 1803 or newer
- Microsoft C++ Build Tools ("Desktop development with C++" workload)
- Microsoft Edge WebView2 Runtime
- Rust stable MSVC toolchain (`stable-msvc`; pinned in
  [`rust-toolchain.toml`](./rust-toolchain.toml))
- Node.js 20 LTS or newer
- pnpm (via `corepack enable`)

## Quick start

```powershell
corepack enable
pnpm install
pnpm dev          # hot-reloading Tauri window
pnpm build        # produces an NSIS installer under target\release\bundle\nsis (workspace root)
pnpm check        # lint + typecheck + test
```

The release build suppresses the console window via
`#![windows_subsystem = "windows"]` in `apps/desktop/src-tauri/src/main.rs`.

## Workspace layout

```
apps/desktop/                  Tauri app — React frontend + Rust backend
  src/                         TypeScript source (modules, platform clients, shared)
  src-tauri/                   Rust source (composition root, modules, platform)
packages/contracts/            Shared TS DTOs (commands, events)
packages/config/               Shared eslint/typescript/prettier presets
crates/dopet-core/             Pure Rust domain + port traits
crates/dopet-contracts/        Pure Rust DTOs mirroring @dopet/contracts
dopet-v001-implementation-plan.md
```

See `CLAUDE.md` for the full module dependency rules and coding-agent
guardrails.

## v0.0.1 capabilities

The release installer ships with a minimal capability set:

- `core:default` only (no `shell`, `fs`, `http`, `opener`, `clipboard`,
  or `global-shortcut`).
- Click-through is set in Rust during init and is **not** exposed as a
  command, so a buggy frontend cannot trap the desktop.
- DevTools are disabled in release builds.
- A conservative CSP allows only local resources.

The only IPC command is `lifecycle_frontend_ready`, invoked by the
frontend after the first paint so Rust can reveal the window without
the white flash that transparent Tauri windows otherwise show on boot.

## Tray

The system tray has two items: **显示/隐藏** and **退出**. Closing the
main window hides it instead of exiting; only the tray's **退出** item
terminates the process.

## Quality gate

The merge gate is enforced by:

```powershell
pnpm check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm build   # Windows release
```

A real-machine smoke test is also required (see the plan §19.4 for the
DPI / multi-monitor matrix).
