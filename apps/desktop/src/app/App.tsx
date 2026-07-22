import { GreetingTypewriter } from '@modules/greeting';
import { FloatingSurface } from '@modules/window-shell';

/**
 * Composition root for the frontend. v0.0.1 renders a single greeting
 * bubble on a transparent floating surface; no business logic lives here.
 */
export function App() {
  return (
    <FloatingSurface>
      <GreetingTypewriter />
    </FloatingSurface>
  );
}
