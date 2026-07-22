# Known Issues

> v0.0.1 is a feature-frozen minimum justifiable product. The issues
> below are scope-deferred, not bugs — they will be addressed in the
> next release per `dopet-v001-implementation-plan.md` §27.

## Behavioural limitations

1. **Single greeting per launch.** The greeting list rotates inside a
   single launch (`Math.random`), but the same string repeats across
   `quit → relaunch`. v0.0.1 has no persistence (intentional).

2. **Single display, single window.** v0.0.1 is a one-window product.
   The greeting always appears on the same monitor the Tauri runtime
   picks. Moving it between monitors is a feature, not a bug.

3. **No keyboard / mouse interaction.** Mouse clicks pass through
   (`ignore_cursor_events = true`), and the window can never receive
   focus (`focusable: false`). This is the product definition, not a
   regression.

4. **No tray balloon notifications.** Disabling `notification` is a
   §3 security requirement; tray events are silent.

## Packaging

5. **NSIS installer is unsigned.** Production deployments must sign
   the binary with an Authenticode certificate. v0.0.1 ships unsigned
   to keep the public bundle reproducible; SmartScreen will warn on
   first run.

6. **Windows-only.** The desktop crate targets MSVC and links
   `windows-sys` for DPI / monitor APIs. macOS / Linux builds are out
   of scope; see §27.

## Operational

7. **WebView2 Runtime is a prerequisite.** Windows 11 ships it; older
   Windows 10 machines (1809+) require a one-time Edge update.

8. **Release build emits warnings about unused `application` field.**
   Tauri 2's schema is forward-compatible with mobile entry points; the
   `tauri::mobile_entry_point` cfg is gated on `cfg(mobile)` and the
   warning is benign.

## Discovered during smoke-test matrix

9. **Tray icon missing on clean install** — see
   `apps/desktop/src-tauri/src/modules/tray/service.rs::load_icon`.
   The fallback is a 1×1 transparent PNG, round-tripped through
   `zlib.inflateSync` to confirm the zlib header is valid (a previous
   hand-crafted fallback was rejected by the `png` crate with
   `InvalidUncompressedBlockLength`). Production builds ship
   `icons/tray.png`.
