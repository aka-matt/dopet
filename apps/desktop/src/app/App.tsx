import { useEffect } from 'react';
import { GreetingTypewriter } from '@modules/greeting';
import { FloatingSurface } from '@modules/window-shell';
import { startWindowDrag } from '@platform/tauri';
import { notifyFrontendReadySafely } from './bootstrap';

/**
 * Composition root for the frontend. v0.0.1 renders a single greeting
 * bubble on a transparent floating surface; no business logic lives
 * here. It only wires module props to platform clients (dragging the
 * surface repositions the window) and sends the lifecycle ready signal.
 */
export function App() {
  // Signal "ready" only after React has committed the first frame —
  // a mount effect is the earliest point with that guarantee (review
  // High #2) — then defer to the animation frame so the hidden window
  // is revealed together with painted content, avoiding a white flash.
  // StrictMode double-invokes effects in dev: the cleanup cancels the
  // first frame callback, and the backend is idempotent anyway.
  useEffect(() => {
    const frame = requestAnimationFrame(() => {
      void notifyFrontendReadySafely();
    });
    return () => cancelAnimationFrame(frame);
  }, []);

  return (
    <FloatingSurface onDragStart={startWindowDrag}>
      <GreetingTypewriter />
    </FloatingSurface>
  );
}
