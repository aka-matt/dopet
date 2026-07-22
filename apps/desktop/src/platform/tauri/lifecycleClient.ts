import { invoke } from '@tauri-apps/api/core';
import {
  FRONTEND_READY_COMMAND,
  type FrontendReadyResult,
} from '@dopet/contracts';

/**
 * Notify Rust that the React tree has rendered its first frame. Rust
 * uses this signal to make the previously-hidden window visible,
 * avoiding the white flash that transparent Tauri windows otherwise
 * show during boot.
 */
export async function notifyFrontendReady(): Promise<FrontendReadyResult> {
  return invoke<FrontendReadyResult>(FRONTEND_READY_COMMAND);
}
