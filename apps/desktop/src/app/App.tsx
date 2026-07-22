import { GreetingTypewriter } from '@modules/greeting';
import { FloatingSurface } from '@modules/window-shell';
import { startWindowDrag } from '@platform/tauri';

/**
 * Composition root for the frontend. v0.0.1 renders a single greeting
 * bubble on a transparent floating surface; no business logic lives
 * here. It only wires module props to platform clients (dragging the
 * surface repositions the window).
 */
export function App() {
  return (
    <FloatingSurface onDragStart={startWindowDrag}>
      <GreetingTypewriter />
    </FloatingSurface>
  );
}
