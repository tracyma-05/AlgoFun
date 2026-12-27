import { useEffect, type KeyboardEvent, type MouseEvent, type PointerEvent, type ReactNode } from 'react';
import { Box, IconButton, Paper, Tooltip } from '@mui/material';
import type { Place } from '../engine/types.ts';
import { useCanvas } from '../lib/hooks.ts';
import type { Store } from '../lib/store.ts';
import type { Pen } from '../pictures/pen.ts';

export interface Touches {
  onPointerDown?(event: PointerEvent<HTMLCanvasElement>): void;
  onPointerMove?(event: PointerEvent<HTMLCanvasElement>): void;
  onPointerUp?(event: PointerEvent<HTMLCanvasElement>): void;
  onPointerCancel?(event: PointerEvent<HTMLCanvasElement>): void;
  onContextMenu?(event: MouseEvent<HTMLCanvasElement>): void;
}

interface StageProps {
  /** Tells screen readers what the picture shows and which keys it takes. */
  about: string;
  paint(pen: Pen, now: number): boolean | void;
  /** The picture is painted again when it changes. */
  follow?: Store;
  /** Returns whether it was a key of the picture. */
  onKey?(key: string): boolean;
  onWheel?(delta: number, at: Place): void;
  /** What fingers and mouse do in it. Without them, the page scrolls. */
  touches?: Touches;
  /** What the browser still does with fingers. */
  touchAction?: 'none' | 'pan-y';
  cursor?: string;
  /** On small screens, where the page scrolls. On large ones the picture takes what is left. */
  height?: string;
  children?: ReactNode;
}

/** Where a point of the window is in the element of the event. */
export const placeIn = (event: { currentTarget: Element; clientX: number; clientY: number }): Place => {
  const { left, top } = event.currentTarget.getBoundingClientRect();
  return [event.clientX - left, event.clientY - top];
};

/** The place of a picture that takes the keyboard. */
export function Stage({ about, paint, follow, onKey, onWheel, touches, touchAction = 'none', cursor, height = 'min(58dvh, 480px)', children }: StageProps) {
  const [canvas, redraw] = useCanvas(paint);
  useEffect(() => follow?.subscribe(redraw), [follow, redraw]);
  useEffect(() => {
    const element = canvas.current;
    if (!element || !onWheel) return;
    // React listens passively, which would let the page scroll along.
    const listen = (event: WheelEvent) => {
      event.preventDefault();
      const lines = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? 20 : 1;
      const { left, top } = element.getBoundingClientRect();
      onWheel(event.deltaY * lines, [event.clientX - left, event.clientY - top]);
    };
    element.addEventListener('wheel', listen, { passive: false });
    return () => element.removeEventListener('wheel', listen);
  }, [canvas, onWheel]);
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.ctrlKey || event.altKey || event.metaKey || !onKey?.(event.key)) return;
    event.preventDefault();
    event.stopPropagation();
  };
  const { onPointerDown, onPointerMove, onPointerUp, onPointerCancel, onContextMenu } = touches ?? {};
  return (
    <Box sx={{ position: 'relative', flex: { md: 1 }, height: { xs: height, md: 'auto' }, minHeight: 0, bgcolor: 'background.paper' }}>
      <Box
        component="canvas"
        ref={canvas}
        role="application"
        aria-label={about}
        tabIndex={0}
        onKeyDown={onKeyDown}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerCancel}
        onContextMenu={onContextMenu}
        sx={{
          position: 'absolute',
          inset: 0,
          width: '100%',
          height: '100%',
          display: 'block',
          cursor,
          touchAction: touches ? touchAction : 'auto',
          '&:focus-visible': { outline: '2px solid', outlineColor: 'primary.main', outlineOffset: -2 },
        }}
      />
      {children}
    </Box>
  );
}

export function FloatingTools({ children }: { children: ReactNode }) {
  return (
    <Paper role="group" aria-label="视图" variant="outlined" sx={{ position: 'absolute', right: 12, top: 12, display: 'flex', flexDirection: 'column', borderRadius: 1 }}>
      {children}
    </Paper>
  );
}

export function Tool({ label, icon, onClick, disabled }: { label: string; icon: ReactNode; onClick(): void; disabled?: boolean }) {
  return (
    <Tooltip title={label}>
      {/* A disabled button shows no tooltip of its own. */}
      <span>
        <IconButton size="small" aria-label={label} onClick={onClick} disabled={disabled}>{icon}</IconButton>
      </span>
    </Tooltip>
  );
}
