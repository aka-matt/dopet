import { FALLBACK_GREETING, Greeting } from './greeting';

/**
 * Pick a random greeting from `greetings`. Never returns `undefined`.
 *
 * @param greetings  source list. Empty -> `FALLBACK_GREETING`.
 * @param random     injectable randomness for deterministic tests.
 */
export function selectRandomGreeting(
  greetings: readonly Greeting[],
  random: () => number = Math.random,
): Greeting {
  if (greetings.length === 0) {
    return FALLBACK_GREETING;
  }

  // Clamp to [0, 1) so `random() === 1` still maps to a valid index.
  const raw = Number.isFinite(random()) ? random() : 0;
  const safe = Math.min(Math.max(raw, 0), 0.9999999);
  const index = Math.floor(safe * greetings.length);
  return greetings[index] ?? greetings[0] ?? FALLBACK_GREETING;
}
