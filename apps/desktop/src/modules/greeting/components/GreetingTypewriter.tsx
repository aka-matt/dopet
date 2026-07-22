import { TypeAnimation } from 'react-type-animation';
import { useGreeting } from '../hooks/useGreeting';

/**
 * The only component allowed to import `react-type-animation`.
 *
 * The library permanently memoizes its internal state, so to swap
 * greeting text after the first render you must remount via `key`.
 * v0.0.1 picks one greeting at startup and never changes it, which is
 * why we don't expose a `key` here.
 */
export function GreetingTypewriter() {
  const greeting = useGreeting();
  return (
    <TypeAnimation
      aria-label={greeting}
      cursor
      repeat={0}
      sequence={[greeting]}
      speed={55}
      wrapper="span"
    />
  );
}
