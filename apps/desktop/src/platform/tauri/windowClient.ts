import { getCurrentWindow } from '@tauri-apps/api/window';

/**
 * Start a native window move-drag. Called from a mousedown handler on
 * the visible surface; Tauri hands the pointer to the OS drag loop
 * (WM_NCLBUTTONDOWN/HTCAPTION on Windows) until the button is released,
 * so no further frontend events are needed mid-drag.
 *
 * Requires the `core:window:allow-start-dragging` capability.
 */
export async function startWindowDrag(): Promise<void> {
  try {
    await getCurrentWindow().startDragging();
  } catch (err) {
    // Non-Tauri hosts (vitest, plain browser dev) have no IPC backend.
    // A failed drag is not fatal — log and continue.
    console.warn('[dopet] startWindowDrag failed', err);
  }
}
