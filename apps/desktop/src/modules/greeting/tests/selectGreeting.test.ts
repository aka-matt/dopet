import { describe, expect, it } from 'vitest';
import { FALLBACK_GREETING } from '../domain/greeting';
import { selectRandomGreeting } from '../domain/selectGreeting';

describe('selectRandomGreeting', () => {
  it('returns the fallback string when the list is empty', () => {
    expect(selectRandomGreeting([])).toBe(FALLBACK_GREETING);
  });

  it('returns the only element when the list has one entry', () => {
    expect(selectRandomGreeting(['hi'], () => 0)).toBe('hi');
    expect(selectRandomGreeting(['hi'], () => 0.9999999)).toBe('hi');
  });

  it('returns the first element when random is near 0', () => {
    expect(selectRandomGreeting(['a', 'b', 'c'], () => 0)).toBe('a');
    expect(selectRandomGreeting(['a', 'b', 'c'], () => 0.0001)).toBe('a');
  });

  it('returns the last element when random is near 1', () => {
    expect(selectRandomGreeting(['a', 'b', 'c'], () => 0.9999)).toBe('c');
  });

  it('clamps when random returns exactly 1', () => {
    expect(selectRandomGreeting(['a', 'b', 'c'], () => 1)).toBe('c');
  });

  it('never returns undefined', () => {
    for (const r of [0, 0.25, 0.5, 0.75, 0.999]) {
      const out = selectRandomGreeting(['only'], () => r);
      expect(out).toBe('only');
    }
  });

  it('falls back when input is empty even with a stub random', () => {
    expect(selectRandomGreeting([], () => Number.NaN)).toBe(FALLBACK_GREETING);
  });
});
