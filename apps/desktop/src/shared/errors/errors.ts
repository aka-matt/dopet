/**
 * UI-facing error envelope mirroring the Rust `AppError`. Components
 * receive this shape so they can render without leaking Tauri or
 * platform details.
 */
export type AppErrorDto = {
  code: string;
  message: string;
  retryable: boolean;
  details?: Record<string, unknown>;
};

export function isAppErrorDto(value: unknown): value is AppErrorDto {
  if (typeof value !== 'object' || value === null) return false;
  const v = value as Record<string, unknown>;
  return (
    typeof v.code === 'string' &&
    typeof v.message === 'string' &&
    typeof v.retryable === 'boolean'
  );
}
