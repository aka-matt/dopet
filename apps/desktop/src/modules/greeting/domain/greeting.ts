/**
 * Domain types for the greeting feature. Kept tiny on purpose — v0.0.1
 * is a single random string chosen at startup.
 */

export type Greeting = string;

/** Fallback used when the data file is empty or invalid. */
export const FALLBACK_GREETING: Greeting = '你好，我是 dopet。';

/** Maximum length accepted from a greeting data file (defensive guard). */
export const MAX_GREETING_LENGTH = 48;
