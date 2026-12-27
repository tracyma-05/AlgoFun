import { useMemo, useRef, useState } from 'react';
import AddRounded from '@mui/icons-material/AddRounded';
import RemoveRounded from '@mui/icons-material/RemoveRounded';
import ZoomOutMapRounded from '@mui/icons-material/ZoomOutMapRounded';
import type { Place } from '../engine/types.ts';
import type { Film } from '../lib/film.ts';
import { lookAround, usePresses } from '../lib/gestures.ts';
import { usePalette, useReducedMotion } from '../lib/hooks.ts';
import { Nodes } from '../pictures/nodes.ts';
import { FilmLegend, FilmNote, Transport } from './FilmParts.tsx';
import { FloatingTools, Stage, Tool } from './Stage.tsx';

/** Places are in units of the scene. `second` is the right button, or a long press. */
export type Edit = { do: 'click'; node: number | null; at: Place; second: boolean } | { do: 'drag'; node: number; to: Place };

interface SceneViewProps {
  film: Film;
  about: string;
  aside?: string;
  /** The mouse changes the picture, instead of moving and scaling the view. */
  onEdit?(edit: Edit): void;
}

const KEY_ZOOM = 1.25;

/** A run on nodes and edges. */
export function SceneView({ film, about, aside, onEdit }: SceneViewProps) {
  const palette = usePalette();
  const isStill = useReducedMotion();
  const [nodes] = useState(() => new Nodes());
  const [isMoved, setMoved] = useState(false);

  const look = useMemo(() => {
    const change = (action: () => void) => {
      action();
      setMoved(nodes.isViewMoved);
      film.repaint();
    };
    return {
      pan: (x: number, y: number) => change(() => nodes.pan(x, y)),
      zoom: (factor: number, at?: Place) => change(() => nodes.zoom(factor, at)),
      reset: () => change(() => nodes.resetView()),
    };
  }, [nodes, film]);
  const wander = useMemo(() => lookAround(look), [look]);

  const click = (at: Place, second: boolean) => {
    const place = nodes.units(at);
    if (place) onEdit?.({ do: 'click', node: nodes.nodeAt(at), at: place, second });
  };
  const dragged = useRef<{ from: Place; node: number | null } | null>(null);
  const edit = usePresses({
    tap: (at) => click(at, false),
    second: (at) => click(at, true),
    drag(from, at) {
      // Looked up once: the nodes move while one of them is dragged.
      if (dragged.current?.from !== from) dragged.current = { from, node: nodes.nodeAt(from) };
      const [{ node }, to] = [dragged.current, nodes.units(at)];
      if (node !== null && to) onEdit?.({ do: 'drag', node, to });
    },
  });

  const onKey = (key: string) => {
    if (onEdit) return film.onKey(key);
    if (key === '+' || key === '=') look.zoom(KEY_ZOOM);
    else if (key === '-') look.zoom(1 / KEY_ZOOM);
    else if (key === '0') look.reset();
    else return film.onKey(key);
    return true;
  };
  const onWheel = useMemo(() => (onEdit ? undefined : (delta: number, at: Place) => look.zoom(1.2 ** (-delta / 60), at)), [!onEdit, look]);

  return (
    <>
      <FilmLegend film={film} />
      <Stage
        about={about}
        follow={film}
        onKey={onKey}
        onWheel={onWheel}
        touches={onEdit ? edit : wander}
        cursor={onEdit ? 'default' : 'grab'}
        paint={(pen, now) => {
          const { step } = film;
          const pace = isStill || edit.isDragging ? 0 : film.isPlaying ? film.pace : 1000;
          nodes.world = film.world;
          nodes.show(step && 'nodes' in step ? step : null, pace, now);
          return nodes.paint(pen, palette, now);
        }}
      >
        {!onEdit && (
          <FloatingTools>
            <Tool label="放大（+）" icon={<AddRounded fontSize="small" />} onClick={() => look.zoom(KEY_ZOOM)} />
            <Tool label="缩小（−）" icon={<RemoveRounded fontSize="small" />} onClick={() => look.zoom(1 / KEY_ZOOM)} />
            <Tool label="显示全部（0）" icon={<ZoomOutMapRounded fontSize="small" />} onClick={look.reset} disabled={!isMoved} />
          </FloatingTools>
        )}
      </Stage>
      <FilmNote film={film} aside={aside} />
      <Transport film={film} />
    </>
  );
}
