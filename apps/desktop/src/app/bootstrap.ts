import { notifyFrontendReady } from '@platform/tauri/lifecycleClient';

/**
 * One-time startup work. Installed before React mounts so the first
 * render already runs with global handlers in place.
 *
 * The ready signal is NOT sent here — it is sent from `App`'s mount
 * effect, which is guaranteed to run after React's first commit (a
 * bare `requestAnimationFrame` after `render()` is not).
 */
export function bootstrap(): void {
  installGlobalErrorHandlers();
}

/**
 * Notify Rust that the first frame has been committed so it can show
 * the hidden window.
 *
 * A transient platform failure (session switch, desktop not ready yet)
 * must not leave the window hidden forever: the IPC is retried a
 * bounded number of times with linear backoff. Retries are safe
 * because the backend only commits its ready flag after a successful
 * `show()` (review Critical #1). A missing Tauri host (plain browser
 * dev) exhausts the retries and stays hidden — the correct fallback.
 */
const MAX_READY_ATTEMPTS = 3;
const READY_RETRY_BASE_DELAY_MS = 400;

export async function notifyFrontendReadySafely(): Promise<void> {
  for (let attempt = 1; attempt <= MAX_READY_ATTEMPTS; attempt++) {
    try {
      await notifyFrontendReady();
      return;
    } catch (err) {
      // Logged via console.warn so it's visible without being noisy.
      console.warn(
        `[dopet] notifyFrontendReady attempt ${attempt}/${MAX_READY_ATTEMPTS} failed`,
        err,
      );
      if (attempt < MAX_READY_ATTEMPTS) {
        await delay(READY_RETRY_BASE_DELAY_MS * attempt);
      }
    }
  }
}

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, ms);
  });
}

function installGlobalErrorHandlers(): void {
  window.addEventListener('error', (event) => {
    console.warn('[dopet][unhandled]', event.error ?? event.message);
  });
  window.addEventListener('unhandledrejection', (event) => {
    console.warn('[dopet][unhandled-rejection]', event.reason);
  });
  // Suppress the WebView2 default context menu. The window receives
  // mouse events so the surface can be dragged, but right-clicks must
  // not show a browser menu on the overlay.
  window.addEventListener('contextmenu', (event) => {
    event.preventDefault();
  });
}
