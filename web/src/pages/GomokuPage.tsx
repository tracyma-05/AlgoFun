import { useEffect, useRef, useState } from 'react';
import { Button } from '@mui/material';
import UndoRounded from '@mui/icons-material/UndoRounded';
import { Buttons, Choice, Segments, Toolbar } from '../components/controls.tsx';
import { Note, type Tone } from '../components/FilmParts.tsx';
import { Stage, Tool } from '../components/Stage.tsx';
import { onRole, roleColor, tint, type Palette } from '../lib/colors.ts';
import { usePresses } from '../lib/gestures.ts';
import { GomokuGame } from '../lib/gomoku.ts';
import { cellAt, fitGrid, moved, NO_GRID, placeName, squareAt, type Grid } from '../lib/grid.ts';
import { usePalette } from '../lib/hooks.ts';
import { useStore } from '../lib/store.ts';
import { inset, type Pen } from '../pictures/pen.ts';
import type { PageProps } from './props.ts';

const LARGEST_CELL = 46;
const HELP = '轮到你了，先连成五个的赢。键盘：方向键移动，空格落子，U 悔棋，N 新的一局';

function message(game: GomokuGame, isThoughtShown: boolean): [Tone, string] {
  if (game.problem) return ['problem', game.problem];
  // Whoever would be next has lost.
  if (game.view.line.length) return game.isMyTurn ? ['problem', '电脑连成了五个，再来一局吧'] : ['done', '你赢了！'];
  if (game.view.over) return ['done', '棋盘下满了，平局'];
  if (game.isThinking) return ['step', '电脑在想……'];
  const { thought } = game;
  if (isThoughtShown && thought && thought.positions > 0) return ['step', `电脑看了 ${thought.depth} 步、${thought.positions} 个局面，剪掉 ${thought.pruned} 个分支；圆点是比较过的走法`];
  return ['step', HELP];
}

export default function GomokuPage({ page: { side, levels } }: PageProps<'gomoku'>) {
  const palette = usePalette();
  const [game] = useState(() => new GomokuGame());
  useEffect(() => {
    game.start();
    return () => game.dispose();
  }, [game]);
  const { moves, isSecond, level, canUndo } = useStore(game);
  const [isThoughtShown, setThoughtShown] = useState(false);
  const [cursor, setCursor] = useState({ at: Math.floor((side * side) / 2), isShown: false });
  const grid = useRef(NO_GRID);

  const touches = usePresses({
    tap(place) {
      const at = cellAt(grid.current, place);
      if (at === null) return;
      setCursor({ at, isShown: false });
      game.play(at);
    },
    second() {},
  });
  const onKey = (key: string) => {
    const to = moved(cursor.at, key, side);
    if (to !== null) setCursor({ at: to, isShown: true });
    else if (key === ' ' || key === 'Enter') {
      setCursor({ ...cursor, isShown: true });
      game.play(cursor.at);
    } else if (key.toLowerCase() === 'u' || key === 'Backspace') game.undo();
    else if (key.toLowerCase() === 'n') game.start();
    else return false;
    return true;
  };

  const stone = moves.indexOf(cursor.at);
  const last = moves.at(-1);
  const about = `五子棋，${placeName(cursor.at, side)}，${stone < 0 ? '空' : stone % 2 ? '白子' : '黑子'}${last === undefined ? '' : `，最后一步在${placeName(last, side)}`}`;
  const [tone, text] = message(game, isThoughtShown);
  return (
    <>
      <Toolbar>
        <Segments label="谁先下" value={isSecond ? 'computer' : 'player'} options={[['player', '我先下（黑）'], ['computer', '电脑先下']]} onChange={(to) => game.start(to === 'computer')} />
        <Choice label="难度" value={level} options={levels.map((name, i) => [i, name] as const)} onChange={(to) => game.setLevel(to)} />
        <Buttons>
          <Button color="inherit" variant="outlined" onClick={() => setThoughtShown(!isThoughtShown)}>{isThoughtShown ? '隐藏思考' : '显示思考'}</Button>
          <Tool label="悔棋（U）" icon={<UndoRounded />} disabled={!canUndo} onClick={() => game.undo()} />
          <Button variant="contained" onClick={() => game.start()}>新的一局</Button>
        </Buttons>
      </Toolbar>
      <Stage
        about={about}
        onKey={onKey}
        touches={touches}
        touchAction="pan-y"
        height="min(76dvh, 100vw)"
        paint={(pen) => {
          grid.current = fitGrid(pen, side, LARGEST_CELL);
          paint(pen, game, grid.current, isThoughtShown, cursor.isShown ? cursor.at : null, palette);
        }}
      />
      <Note tone={tone} aside={`第 ${moves.length} 手`}>{text}</Note>
    </>
  );
}

function paint(pen: Pen, { moves, view, thought }: GomokuGame, grid: Grid, isThoughtShown: boolean, cursor: number | null, p: Palette) {
  const { x, y, cell, side } = grid;
  const disc = (at: number, radius: number, color: string) => {
    const place = squareAt(grid, at);
    pen.disc(place.x + cell / 2, place.y + cell / 2, radius, color);
  };
  pen.fill({ x, y, w: cell * side, h: cell * side }, tint(p.surface, roleColor('best', p.dark), 0.35), 6);
  const length = cell * (side - 1);
  for (let i = 0; i < side; i++) {
    pen.fill({ x: x + cell / 2, y: y + cell * (i + 0.5) - 0.5, w: length, h: 1 }, p.muted);
    pen.fill({ x: x + cell * (i + 0.5) - 0.5, y: y + cell / 2, w: 1, h: length }, p.muted);
  }
  for (const [row, column] of [[3, 3], [3, 11], [7, 7], [11, 3], [11, 11]]) disc(row * side + column, Math.max(cell * 0.08, 1.5), p.muted);
  if (isThoughtShown) thought?.considered.forEach((at) => at !== thought.at && disc(at, cell * 0.16, roleColor('range', p.dark)));
  moves.forEach((at, i) => {
    const place = inset(squareAt(grid, at), cell * 0.07);
    disc(at, cell * 0.43, i % 2 ? onRole('black', false) : roleColor('black', false));
    pen.outline(place, p.muted, 1, cell * 0.43);
    if (view.line.includes(at)) pen.outline(place, roleColor('done', p.dark), Math.max(cell * 0.1, 2), cell * 0.43);
    if (i === moves.length - 1) disc(at, cell * 0.12, roleColor('active', i % 2 === 0));
  });
  if (cursor !== null) pen.outline(squareAt(grid, cursor), p.text, 2, 3);
}
