/**
 * Frontend-facing IPC command names and their DTOs.
 *
 * v0.0.1 exposes exactly one command: `lifecycle_frontend_ready`.
 * Future commands follow `<module>_<action>` snake_case (e.g.
 * `window_set_interaction_mode`, `ai_start_conversation`).
 */

export const FRONTEND_READY_COMMAND = 'lifecycle_frontend_ready' as const;

/** Result returned by `lifecycle_frontend_ready`. */
export type FrontendReadyResult = {
  /** True when the main window is now visible. */
  shown: boolean;
};
