import { render } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import greetings from '../data/greetings.zh-CN.json';
import { GreetingTypewriter } from '../components/GreetingTypewriter';
import { FALLBACK_GREETING } from '../domain/greeting';

describe('GreetingTypewriter', () => {
  it('renders a greeting chosen from the data file', () => {
    const { container } = render(<GreetingTypewriter />);
    // The wrapper span carries aria-label set to the chosen greeting.
    // The choice is random, so we assert it's one of the data values
    // (or the fallback).
    const wrapper = container.querySelector('span[aria-label]');
    expect(wrapper).not.toBeNull();
    const label = wrapper?.getAttribute('aria-label') ?? '';
    const allowed = (greetings as readonly string[]).concat(FALLBACK_GREETING);
    expect(allowed).toContain(label);
  });
});
