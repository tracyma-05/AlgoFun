import { useEffect, useState, type MouseEvent, type PointerEvent } from 'react';
import type { Place } from '../engine/types.ts';
import { placeIn, type Touches } from '../components/Stage.tsx';

interface Moves {
  pan(x: number, y: number): void;
  zoom(factor: number, at: Place): void;
}

/** One finger or the mouse moves the view, two fingers also scale it. */
export function lookAround({ pan, zoom }: Moves): Touches {
  const fingers = new Map<number, Place>();
  const middle = (): Place => {
    const all = [...fingers.values()];
    return [all.reduce((sum, f) => sum + f[0], 0) / all.length, all.reduce((sum, f) => sum + f[1], 0) / all.length];
  };
  const spread = () => {
    const [a, b] = [...fingers.values()];
    return b ? Math.hypot(a[0] - b[0], a[1] - b[1]) : 0;
  };
  const release = (event: PointerEvent) => void fingers.delete(event.pointerId);
  return {
    onPointerDown(event) {
      if (event.button !== 0 || fingers.size >= 2) return;
      event.currentTarget.setPointerCapture(event.pointerId);
      fingers.set(event.pointerId, placeIn(event));
    },
    onPointerMove(event) {
      if (!fingers.has(event.pointerId)) return;
      const [from, wide] = [middle(), spread()];
      fingers.set(event.pointerId, placeIn(event));
      const [to, wider] = [middle(), spread()];
      pan(to[0] - from[0], to[1] - from[1]);
      if (wide > 0 && wider > 0) zoom(wider / wide, to);
    },
    onPointerUp: release,
    onPointerCancel: release,
  };
}

/** Further than this from where it went down, the pointer drags. */
const SLACK = 4;
const LONG_PRESS = 500;

export interface Presses {
  tap(at: Place): void;
  /** The right button, or a finger that stays. */
  second(at: Place): void;
  /** `from` is where the pointer went down. */
  drag?(from: Place, to: Place): void;
}

class PressTouches implements Touches {
  handlers: Presses;
  #press: { from: Place; isDragging: boolean } | null = null;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** Some browsers also report a long press as the right button. */
  #wasLong = false;

  constructor(handlers: Presses) {
    this.handlers = handlers;
  }

  get isDragging() {
    return this.#press?.isDragging ?? false;
  }

  readonly end = () => {
    clearTimeout(this.#timer);
    this.#press = null;
  };

  readonly onPointerDown = (event: PointerEvent<HTMLCanvasElement>) => {
    if (event.button !== 0 || !event.isPrimary) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    const from = placeIn(event);
    this.end();
    this.#press = { from, isDragging: false };
    this.#wasLong = false;
    if (event.pointerType !== 'touch') return;
    this.#timer = setTimeout(() => {
      this.end();
      this.#wasLong = true;
      this.handlers.second(from);
    }, LONG_PRESS);
  };

  readonly onPointerMove = (event: PointerEvent<HTMLCanvasElement>) => {
    const press = this.#press;
    if (!press || !event.isPrimary) return;
    const at = placeIn(event);
    if (!press.isDragging) {
      if (Math.hypot(at[0] - press.from[0], at[1] - press.from[1]) <= SLACK) return;
      press.isDragging = true;
      clearTimeout(this.#timer);
    }
    this.handlers.drag?.(press.from, at);
  };

  readonly onPointerUp = (event: PointerEvent<HTMLCanvasElement>) => {
    const press = this.#press;
    if (!event.isPrimary) return;
    this.end();
    if (press && !press.isDragging) this.handlers.tap(placeIn(event));
  };

  readonly onPointerCancel = this.end;

  readonly onContextMenu = (event: MouseEvent<HTMLCanvasElement>) => {
    event.preventDefault();
    this.end();
    if (!this.#wasLong) this.handlers.second(placeIn(event));
    this.#wasLong = false;
  };
}

/** Clicks, right clicks and drags, and what stands for them with a finger. */
export function usePresses(handlers: Presses) {
  const [touches] = useState(() => new PressTouches(handlers));
  useEffect(() => void (touches.handlers = handlers));
  useEffect(() => touches.end, [touches]);
  return touches;
}
