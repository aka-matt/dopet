import { useMemo } from 'react';
import greetings from '../data/greetings.zh-CN.json';
import { selectRandomGreeting } from '../domain/selectGreeting';

/**
 * Pick a single greeting at startup. `useMemo` with `[]` ensures the
 * choice is stable across re-renders; the animation library memoizes
 * internally so we never re-roll later.
 */
export function useGreeting(): string {
  return useMemo(() => selectRandomGreeting(greetings), []);
}
