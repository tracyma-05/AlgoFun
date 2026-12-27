import type { Film } from '../lib/film.ts';
import { usePalette } from '../lib/hooks.ts';
import { paintCells } from '../pictures/cells.ts';
import { FilmLegend, FilmNote, Transport } from './FilmParts.tsx';
import { Stage } from './Stage.tsx';

/** A run on arrays, tables or a maze. */
export function TraceView({ film, isMaze = false }: { film: Film; isMaze?: boolean }) {
  const palette = usePalette();
  return (
    <>
      <FilmLegend film={film} />
      <Stage
        about="算法演示。空格播放或暂停，左右方向键一步步看"
        follow={film}
        onKey={(key) => film.onKey(key)}
        paint={(pen) => {
          const { step, opened } = film;
          if (step && 'cells' in step && opened?.panels) paintCells(pen, opened.panels, step, isMaze, palette);
        }}
      />
      <FilmNote film={film} />
      <Transport film={film} />
    </>
  );
}
