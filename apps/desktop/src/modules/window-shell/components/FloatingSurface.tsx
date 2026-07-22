import type { MouseEvent, PropsWithChildren } from 'react';
import './FloatingSurface.css';

interface FloatingSurfaceProps extends PropsWithChildren {
  /**
   * Called when the user presses the primary mouse button anywhere on
   * the surface. The composition root wires this to the platform drag
   * client so the window follows the pointer until release.
   */
  onDragStart?: () => void;
}

/**
 * The single visible UI surface for v0.0.1. It is fully filled by its
 * child (the typewriter), has a soft translucent background, and acts
 * as the drag handle for moving the window. The window itself is NOT
 * click-through so this surface can receive mouse events.
 */
export function FloatingSurface({ children, onDragStart }: FloatingSurfaceProps) {
  const handleMouseDown = (event: MouseEvent<HTMLDivElement>) => {
    if (event.button !== 0) {
      return;
    }
    // Prevent the WebView2 text-selection / image-drag gestures from
    // competing with the native window drag.
    event.preventDefault();
    onDragStart?.();
  };

  return (
    <div className="floatingSurface" onMouseDown={handleMouseDown}>
      {children}
    </div>
  );
}
