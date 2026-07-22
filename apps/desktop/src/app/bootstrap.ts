import { notifyFrontendReady } from '@platform/tauri/lifecycleClient';

/**
 * One-time startup work. Installed before React mounts so the first
 * render already runs with global handlers in place.
 *
 * Note: `notifyFrontendReady` is intentionally NOT awaited here. The
 * plan calls for the IPC to fire AFTER the first paint so the
 * transparent window never shows a white flash. `main.tsx` calls
 * `requestAnimationFrame(notifyFrontendReadySafely)` immediately after
 * `createRoot(...).render(...)` to enforce that ordering.
 */
export function bootstrap(): void {
  installGlobalErrorHandlers();
}

/**
 * Notify Rust that the first paint is done. Wrapped so a missing
 * command (e.g. dev-mode with no Tauri host) doesn't take down the
 * whole window — the window will simply stay hidden, which is the
 * correct fallback.
 */
export async function notifyFrontendReadySafely(): Promise<void> {
  try {
    await notifyFrontendReady();
  } catch (err) {
    // Logged via console.warn so it's visible without being noisy.
    console.warn('[dopet] notifyFrontendReady failed', err);
  }
}

function installGlobalErrorHandlers(): void {
  window.addEventListener('error', (event) => {
    console.warn('[dopet][unhandled]', event.error ?? event.message);
  });
  window.addEventListener('unhandledrejection', (event) => {
    console.warn('[dopet][unhandled-rejection]', event.reason);
  });
  // Suppress the WebView2 default context menu. The window is click-
  // through on the desktop, but right-clicks that reach the webview
  // (e.g. via accessibility tooling or future non-click-through modes)
  // should not show a browser menu in a non-interactive overlay.
  window.addEventListener('contextmenu', (event) => {
    event.preventDefault();
  });
}
