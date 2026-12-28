import { useEffect, useRef, useState } from 'react';
import { Button } from '@mui/material';
import { Amount, Buttons, Toolbar } from '../components/controls.tsx';
import { Note } from '../components/FilmParts.tsx';
import { Stage } from '../components/Stage.tsx';
import { call, freshSeed } from '../engine/index.ts';
import type { LightsAct, LightsView } from '../engine/types.ts';
import { onRole, roleColor, tint, type Palette } from '../lib/colors.ts';
import { useGame } from '../lib/game.ts';
import { usePresses } from '../lib/gestures.ts';
import { cellAt, fitGrid, moved, NO_GRID, placeName, squareAt, type Grid } from '../lib/grid.ts';
import { usePalette } from '../lib/hooks.ts';
import { inset, type Pen } from '../pictures/pen.ts';
import type { PageProps } from './props.ts';

const LARGEST_LAMP = 76;
const PAUSE = 350;
const HELP = '按一盏灯，它和上下左右一起变。键盘：方向键移动，空格按下，H 提示，N 新的一局';

/** Lights out, with the pointer or the keyboard. */
export default function LightsPage({ page }: PageProps<'lights'>) {
  const palette = usePalette();
  const [side, setSide] = useState(5);
  const [hasHints, setHints] = useState(false);
  /** Presses one lamp after the other. */
  const [isSolving, setSolving] = useState(false);
  const [cursor, setCursor] = useState({ at: 12, isShown: false });
  const grid = useRef(NO_GRID);
  const { view, act, restart } = useGame<LightsAct, LightsView>(
    () => call('lights', { side, seed: freshSeed() }),
    (lights, act) => call('lightsDo', { lights, act }),
    { do: 'look' },
  );

  const next = view?.solution[0];
  useEffect(() => {
    if (!isSolving) return;
    if (next === undefined) return setSolving(false);
    const timer = setTimeout(() => act({ do: 'press', at: next }), PAUSE);
    return () => clearTimeout(timer);
    // `act` only reaches for the game that is open.
  }, [isSolving, next]);

  const start = (to = side) => {
    setSolving(false);
    setSide(to);
    setCursor({ at: Math.floor((to * to) / 2), isShown: false });
    restart();
  };
  const press = (at: number) => {
    setSolving(false);
    act({ do: 'press', at });
  };
  const touches = usePresses({
    tap(place) {
      const at = cellAt(grid.current, place);
      if (at === null) return;
      setCursor({ at, isShown: false });
      press(at);
    },
    second() {},
  });
  const onKey = (key: string) => {
    const to = moved(cursor.at, key, side);
    if (to !== null) setCursor({ at: to, isShown: true });
    else if (key === ' ' || key === 'Enter') {
      setCursor({ ...cursor, isShown: true });
      press(cursor.at);
    } else if (key.toLowerCase() === 'h') setHints(!hasHints);
    else if (key.toLowerCase() === 'n') start();
    else return false;
    return true;
  };

  const isHinted = hasHints && view?.solution.includes(cursor.at);
  return (
    <>
      <Toolbar>
        <Amount label="边长" value={side} min={page.minSide} max={page.maxSide} step={1} width={100} onChange={(to) => to !== side && start(to)} />
        <Buttons>
          <Button color="inherit" variant="outlined" onClick={() => setHints(!hasHints)}>{hasHints ? '隐藏提示' : '显示提示'}</Button>
          <Button color="inherit" variant="outlined" onClick={() => setSolving(!isSolving)} disabled={!view || view.done}>{isSolving ? '停下' : '自动完成'}</Button>
          <Button
            color="inherit"
            variant="outlined"
            onClick={() => {
              setSolving(false);
              act({ do: 'restart' });
            }}
          >
            重来
          </Button>
          <Button variant="contained" onClick={() => start()}>新的一局</Button>
        </Buttons>
      </Toolbar>
      <Stage
        about={`点灯，${placeName(cursor.at, side)}，${view?.lamps[cursor.at] === '1' ? '亮' : '灭'}${isHinted ? '，要按' : ''}`}
        onKey={onKey}
        touches={touches}
        touchAction="pan-y"
        height="min(70dvh, 100vw)"
        paint={(pen) => {
          if (!view) return;
          grid.current = fitGrid(pen, view.side, LARGEST_LAMP);
          paint(pen, view, grid.current, hasHints, cursor.isShown ? cursor.at : null, palette);
        }}
      />
      <Note tone={view?.done ? 'done' : 'step'} quiet={isSolving} aside={view && `按了 ${view.presses} 次 · 最少还要 ${view.solution.length} 次`}>
        {view?.done ? `全部熄灭了，按了 ${view.presses} 次` : hasHints ? '按下所有带圆点的灯，先后顺序没有关系' : HELP}
      </Note>
    </>
  );
}

function paint(pen: Pen, view: LightsView, grid: Grid, hasHints: boolean, cursor: number | null, p: Palette) {
  const { cell } = grid;
  [...view.lamps].forEach((lamp, at) => {
    const isLit = lamp === '1';
    const place = inset(squareAt(grid, at), Math.max(cell * 0.05, 1));
    pen.fill(place, isLit ? roleColor('best', p.dark) : tint(p.surface, p.text, 0.2), cell * 0.16);
    if (hasHints && view.solution.includes(at)) pen.disc(place.x + place.w / 2, place.y + place.h / 2, cell * 0.13, isLit ? onRole('best', p.dark) : p.text);
    if (cursor === at) pen.outline(place, p.text, 3, cell * 0.16);
  });
}
