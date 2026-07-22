# Smoke-Test Matrix

> Manual verification steps performed on a real Windows 11 machine before
> tagging v0.0.1. v0.0.1 is a *visible* product — automated UI tests
> don't catch a missing transparent pixel — so this checklist is part of
> the Definition of Done (`dopet-v001-implementation-plan.md` §26).

## Pre-flight

- [ ] Edge WebView2 Runtime version >= `123.x` installed.
- [ ] Microsoft C++ Build Tools present (`cl.exe` reachable on PATH via
      "x64 Native Tools Command Prompt" or `ilammy/msvc-dev-cmd`).
- [ ] `pnpm install --frozen-lockfile` succeeds.
- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace
      --all-targets -- -D warnings`, and `cargo test --workspace` are all
      green.
- [ ] `pnpm check` is green.

## Cold-start

1. `pnpm dev` from repo root.
2. The Tauri window appears within ~3 s of `VITE ready`.
3. A Chinese greeting types character-by-character (≈55 ms/char) starting
   in the bottom-right of the work area.
4. Taskbar shows no entry for `dopet` (`skipTaskbar: true`).
5. Title bar is absent (`decorations: false`).
6. Hovering the cursor over the greeting does **not** highlight text
   (`user-select: none`).

## Interaction model

1. Click anywhere on the desktop behind the greeting — the click lands
   on the underlying window. The greeting does **not** consume clicks.
2. `Alt+Tab` does not focus the greeting window (`focusable: false`).
3. Right-click on the greeting — no browser context menu appears
   (`contextmenu` listener suppresses it).
4. Close button (if reached via Tray › Quit) — process exits cleanly
   (release builds use `windows_subsystem = "windows"`; no console
   window pops).
5. Tray left-click toggles visibility: show → hide → show.
6. Tray right-click → menu shows 显示 / 隐藏 / 退出. Clicking 退出 exits
   the process within ~1 s.

## DPI scaling (single monitor)

Repeat cold-start at each scale and confirm the bottom-right margin is
~24 logical px (≈24, 30, 36 physical px on 100%, 125%, 150%).

- [ ] Display settings → Scale → 100%
- [ ] Display settings → Scale → 125%
- [ ] Display settings → Scale → 150%

If margin drifts more than a couple of pixels, the placement service has
lost the per-monitor work area or the DPI scale factor (`scale_factor`
from `current_monitor().scale_factor()`).

## Multi-monitor

With two or more displays attached:

1. Primary display 100%, secondary 125% (or vice-versa).
2. Drag the window — wait, v0.0.1 is single-window; the window is
   centered on the monitor the Tauri runtime picks. Confirm:
   - [ ] Window stays on the monitor it started on.
   - [ ] Taskbar on each monitor does not gain an entry.
   - [ ] Disconnecting the secondary monitor does not crash the process.

## Non-primary taskbar placement

With the taskbar moved to the **top** of the work area, or with a
secondary taskbar on an adjacent monitor:

- [ ] 24-px margin is measured from the *visible* work area, not from
      the raw monitor rectangle.

## Installer / uninstaller

1. `pnpm build` from repo root.
2. Open
   `apps\desktop\src-tauri\target\release\bundle\nsis\dopet_0.0.1_x64-setup.exe`.
3. Accept default install location (`%LOCALAPPDATA%\Programs\dopet`).
4. Launch from Start Menu — same cold-start checklist passes.
5. Close via tray 退出.
6. `Apps & Features` → `dopet` → Uninstall. Confirm:
   - [ ] Install directory removed.
   - [ ] No registry keys left behind.
   - [ ] No scheduled tasks, services, or background processes remain.

## WebView2 / Edge runtime

- [ ] Confirm the installed WebView2 Runtime version with
      `Get-ItemProperty -Path
      "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
      | Select-Object pv`. The v0.0.1 smoke test was performed on
      `131.x` and `132.x`.
- [ ] `pnpm dev` works with WebView2 already running.
- [ ] Cold-boot the machine, run `pnpm dev` once WebView2 auto-start
      service is up — first paint is correct (no white flash).

## Failure-mode checklist

- [ ] Kill the running process mid-typewriter — relaunch picks a fresh
      greeting (selector uses `Math.random()`).
- [ ] Uninstall WebView2 and relaunch — Tauri fails fast with a clear
      error rather than hanging on `expect("error while running dopet")`.
- [ ] Move `dopet` to a path containing Chinese characters; tray still
      loads.

## Definition of Done sign-off

Once every box above is checked on a real machine, the v0.0.1 release
is shippable. Append the date, the operator's initials, and a link to
the run output here:

> Verified on: <DATE>
> Tested by: <NAME>
> Build SHA: <SHA>
