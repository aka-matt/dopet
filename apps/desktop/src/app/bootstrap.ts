import { notifyFrontendReady } from '@platform/tauri/lifecycleClient';

/**
 * One-time startup work. Installed before React mounts so the first
 * render already runs with global handlers in place.
 */
export async function bootstrap(): Promise<void> {
  installGlobalErrorHandlers();
  await notifyFrontendReadySafely();
}

/**
 * Notify Rust that the first paint is done. Wrapped so a missing
 * command (e.g. dev-mode with no Tauri host) doesn't take down the
 * whole window — the window will simply stay hidden, which is the
 * correct fallback.
 */
async function notifyFrontendReadySafely(): Promise<void> {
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
}
