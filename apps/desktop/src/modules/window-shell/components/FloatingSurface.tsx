import type { PropsWithChildren } from 'react';
import './FloatingSurface.css';

/**
 * The single visible UI surface for v0.0.1. It is fully filled by its
 * child (the typewriter), has a soft translucent background, and
 * ignores pointer events — the window itself handles click-through.
 */
export function FloatingSurface({ children }: PropsWithChildren) {
  return <div className="floatingSurface">{children}</div>;
}
