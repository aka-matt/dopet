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

  // Sample `random` exactly once: the validated value is the value used.
  // A second call would either shift the result or break deterministic
  // test doubles that count invocations.
  const candidate = random();
  const raw = Number.isFinite(candidate) ? candidate : 0;
  const safe = Math.min(Math.max(raw, 0), 0.9999999);
  const index = Math.floor(safe * greetings.length);
  return greetings[index] ?? greetings[0] ?? FALLBACK_GREETING;
}
