import { useEffect, useMemo, useState } from 'react';
import AddRounded from '@mui/icons-material/AddRounded';
import RemoveRounded from '@mui/icons-material/RemoveRounded';
import ZoomOutMapRounded from '@mui/icons-material/ZoomOutMapRounded';
import { Amount, Choice, Picks, Toolbar } from '../components/controls.tsx';
import { Note } from '../components/FilmParts.tsx';
import { FloatingTools, Stage, Tool } from '../components/Stage.tsx';
import type { PageOf } from '../engine/types.ts';
import { channels } from '../lib/colors.ts';
import { Explorer } from '../lib/explorer.ts';
import { times } from '../lib/format.ts';
import { lookAround } from '../lib/gestures.ts';
import { usePalette } from '../lib/hooks.ts';
import { useStore } from '../lib/store.ts';
import type { PageProps } from './props.ts';

const KEY_ZOOM = 1.25;
const KEY_PAN = 60;

function Controls({ explorer, page }: { explorer: Explorer; page: PageOf<'fractal'> }) {
  const { params, palette } = useStore(explorer);
  return (
    <Toolbar>
      {page.params.map((param, i) => (
        <Amount key={param.label} label={param.label} value={params[i]} min={param.min} max={param.max} step={param.step} width={150} onChange={(to) => explorer.set({ params: params.with(i, to) })} />
      ))}
      {page.presets.length > 0 && (
        <Picks
          label="预设"
          options={page.presets.map((preset) => preset.label)}
          onPick={(i) => {
            explorer.set({ params: page.presets[i].values });
            explorer.home();
          }}
        />
      )}
      <Choice label="配色" value={palette} options={page.palettes.map((name, i) => [i, name])} onChange={(to) => explorer.set({ palette: to })} />
    </Toolbar>
  );
}

function Scale({ explorer }: { explorer: Explorer }) {
  const { zoom, problem } = useStore(explorer);
  return <Note tone={problem ? 'problem' : 'step'} aside={`放大 ${times(zoom)}`}>{problem ?? '滚轮或双指缩放，拖动平移'}</Note>;
}

/** Fractals are drawn in a worker; the last picture stands in for the next one. */
export default function FractalPage({ id, page }: PageProps<'fractal'>) {
  const palette = usePalette();
  const [explorer] = useState(() => new Explorer(id, page.params.map((param) => param.default), page.maxZoom));
  useEffect(() => () => explorer.dispose(), [explorer]);
  const touches = useMemo(() => lookAround({ pan: (x, y) => explorer.pan(x, y), zoom: (factor, at) => explorer.zoomBy(factor, at) }), [explorer]);
  const onWheel = useMemo(() => (delta: number, at: readonly [number, number]) => explorer.zoomBy(KEY_ZOOM ** (-delta / 60), at), [explorer]);
  const onKey = (key: string) => {
    if (key === 'ArrowLeft') explorer.pan(KEY_PAN, 0);
    else if (key === 'ArrowRight') explorer.pan(-KEY_PAN, 0);
    else if (key === 'ArrowUp') explorer.pan(0, KEY_PAN);
    else if (key === 'ArrowDown') explorer.pan(0, -KEY_PAN);
    else if (key === '+' || key === '=') explorer.zoomBy(KEY_ZOOM);
    else if (key === '-') explorer.zoomBy(1 / KEY_ZOOM);
    else if (key === '0' || key === 'Home') explorer.home();
    else return false;
    return true;
  };
  return (
    <>
      <Controls explorer={explorer} page={page} />
      <Stage
        about="分形图。方向键平移，加减号缩放，0 复位"
        follow={explorer.picture}
        onKey={onKey}
        onWheel={onWheel}
        touches={touches}
        cursor="grab"
        paint={(pen) => explorer.paint(pen, channels(palette.surface), window.devicePixelRatio || 1)}
      >
        <FloatingTools>
          <Tool label="放大（+）" icon={<AddRounded fontSize="small" />} onClick={() => explorer.zoomBy(KEY_ZOOM)} />
          <Tool label="缩小（−）" icon={<RemoveRounded fontSize="small" />} onClick={() => explorer.zoomBy(1 / KEY_ZOOM)} />
          <Tool label="复位（0）" icon={<ZoomOutMapRounded fontSize="small" />} onClick={() => explorer.home()} />
        </FloatingTools>
      </Stage>
      <Scale explorer={explorer} />
    </>
  );
}
