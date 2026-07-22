import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { FloatingSurface } from '../components/FloatingSurface';

describe('FloatingSurface', () => {
  it('renders its children', () => {
    render(<FloatingSurface>hello</FloatingSurface>);
    expect(screen.getByText('hello')).toBeTruthy();
  });

  it('calls onDragStart on primary-button mousedown', () => {
    const onDragStart = vi.fn();
    render(<FloatingSurface onDragStart={onDragStart}>drag me</FloatingSurface>);
    fireEvent.mouseDown(screen.getByText('drag me'), { button: 0 });
    expect(onDragStart).toHaveBeenCalledTimes(1);
  });

  it('ignores non-primary buttons', () => {
    const onDragStart = vi.fn();
    render(<FloatingSurface onDragStart={onDragStart}>drag me</FloatingSurface>);
    const surface = screen.getByText('drag me');
    fireEvent.mouseDown(surface, { button: 1 });
    fireEvent.mouseDown(surface, { button: 2 });
    expect(onDragStart).not.toHaveBeenCalled();
  });

  it('does not throw when onDragStart is not provided', () => {
    render(<FloatingSurface>plain</FloatingSurface>);
    expect(() => {
      fireEvent.mouseDown(screen.getByText('plain'), { button: 0 });
    }).not.toThrow();
  });
});
