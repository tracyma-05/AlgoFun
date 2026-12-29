import { useRef, useState } from 'react';
import { Note, type Tone } from '../components/FilmParts.tsx';
import { Stage } from '../components/Stage.tsx';
import { VersusBar } from '../components/VersusBar.tsx';
import { onRole, roleColor, tint, type Palette } from '../lib/colors.ts';
import { usePresses } from '../lib/gestures.ts';
import { cellAt, fitGrid, moved, NO_GRID, placeName, squareAt, type Grid } from '../lib/grid.ts';
import { usePalette, useVersus } from '../lib/hooks.ts';
import { useStore } from '../lib/store.ts';
import { XiangqiGame } from '../lib/xiangqi.ts';
import { inset, type Pen } from '../pictures/pen.ts';
import type { PageProps } from './props.ts';

const LARGEST_CELL = 66;
const HELP = '轮到你了，点棋子，再点要去的地方。键盘：方向键移动，空格选子和落子，U 悔棋，N 新的一局';

function message(game: XiangqiGame, isThoughtShown: boolean): [Tone, string] {
  if (game.problem) return ['problem', game.problem];
  const { outcome, check } = game.view;
  if (outcome) {
    if (outcome.winner === null) return ['done', `${outcome.why}，和棋`];
    return outcome.winner === game.me ? ['done', `${outcome.why}，你赢了！`] : ['problem', `${outcome.why}，电脑赢了，再来一局吧`];
  }
  if (game.isBusy) return ['step', '电脑在想……'];
  if (check) return ['problem', '将军！先保护好你的将帅'];
  const { thought } = game;
  if (isThoughtShown && thought) return ['step', `电脑看了 ${thought.depth} 步、${thought.positions} 个局面，剪掉 ${thought.pruned} 个分支`];
  return ['step', HELP];
}

const nameOf = ([name, side]: readonly [string, number]) => `${side ? '黑' : '红'}${name}`;

/** Chinese chess against the computer, with the pointer or the keyboard. */
export default function XiangqiPage({ page: { rows, columns, levels, level } }: PageProps<'xiangqi'>) {
  const palette = usePalette();
  const game = useVersus(() => new XiangqiGame(level));
  const { moves, view, isSecond, chosen, targets } = useStore(game);
  const [isThoughtShown, setThoughtShown] = useState(false);
  /** Where it is on the screen. */
  const [cursor, setCursor] = useState({ at: rows * columns - 1 - Math.floor(columns / 2), isShown: false });
  const grid = useRef(NO_GRID);
  /** Between a cell of the game and its place on the screen: the player's pieces are at the bottom. */
  const turned = (at: number) => (isSecond ? rows * columns - 1 - at : at);

  const touches = usePresses({
    tap(place) {
      const at = cellAt(grid.current, place);
      if (at === null) return;
      setCursor({ at, isShown: false });
      game.press(turned(at));
    },
    second() {},
  });
  const onKey = (key: string) => {
    const to = moved(cursor.at, key, columns, rows);
    if (to !== null) setCursor({ at: to, isShown: true });
    else if (key === ' ' || key === 'Enter') {
      setCursor({ ...cursor, isShown: true });
      game.press(turned(cursor.at));
    } else if (key.toLowerCase() === 'u' || key === 'Backspace') game.undo();
    else if (key.toLowerCase() === 'n') game.start();
    else return false;
    return true;
  };

  const here = view.pieces[turned(cursor.at)];
  const piece = chosen === null ? null : view.pieces[chosen];
  const about = [
    `象棋，${placeName(cursor.at, columns)}，${here ? nameOf(here) : '空'}`,
    piece && `选中了${nameOf(piece)}${targets.includes(turned(cursor.at)) ? '，可以走到这里' : ''}`,
    view.name && `最后一步是${view.name}`,
  ].filter(Boolean).join('，');
  const [tone, text] = message(game, isThoughtShown);
  return (
    <>
      <VersusBar game={game} levels={levels} first="红" isThoughtShown={isThoughtShown} onThought={setThoughtShown} />
      <Stage
        about={about}
        onKey={onKey}
        touches={touches}
        touchAction="pan-y"
        height="min(80dvh, 110vw)"
        paint={(pen) => {
          grid.current = fitGrid(pen, columns, LARGEST_CELL, rows);
          paintBoard(pen, grid.current, palette);
          paintPieces(pen, game, grid.current, turned, palette);
          if (cursor.isShown) pen.outline(squareAt(grid.current, cursor.at), palette.text, 2, 3);
        }}
      />
      <Note tone={tone} aside={`${view.name ? `${view.name} · ` : ''}第 ${moves.length} 步`}>{text}</Note>
    </>
  );
}

function paintBoard(pen: Pen, { x, y, cell, side, rows }: Grid, p: Palette) {
  pen.fill({ x, y, w: cell * side, h: cell * rows }, tint(p.surface, roleColor('best', p.dark), 0.35), 6);
  const line = (row1: number, column1: number, row2: number, column2: number) =>
    [x + (column1 + 0.5) * cell, y + (row1 + 0.5) * cell, x + (column2 + 0.5) * cell, y + (row2 + 0.5) * cell] as const;
  const [bottom, right, river] = [rows - 1, side - 1, rows / 2];
  const lines = Array.from({ length: rows }, (_, row) => line(row, 0, row, right));
  // Only the outer lines cross the river.
  for (let column = 0; column < side; column++) {
    if (column % right === 0) lines.push(line(0, column, bottom, column));
    else lines.push(line(0, column, river - 1, column), line(river, column, bottom, column));
  }
  for (const top of [0, bottom - 2]) lines.push(line(top, 3, top + 2, 5), line(top, 5, top + 2, 3));
  pen.lines(lines, p.muted, 1);
  pen.text('楚 河', x + cell * 2.5, y + cell * river, cell * 0.42, p.muted);
  pen.text('汉 界', x + cell * 6.5, y + cell * river, cell * 0.42, p.muted);
}

function paintPieces(pen: Pen, { view, moves, chosen, targets }: XiangqiGame, grid: Grid, turned: (at: number) => number, p: Palette) {
  const { cell } = grid;
  const around = (at: number, width: number) => inset(squareAt(grid, turned(at)), (cell * (1 - width)) / 2);
  const center = (at: number) => {
    const { x, y } = squareAt(grid, turned(at));
    return [x + cell / 2, y + cell / 2] as const;
  };
  moves.at(-1)?.forEach((at) => pen.outline(around(at, 0.94), roleColor('active', p.dark), 2, 4));
  view.pieces.forEach((piece, at) => {
    if (!piece) return;
    const [name, side] = piece;
    // Light in both looks, like the wooden ones: red and black are hard to tell apart on a dark ground.
    const ink = roleColor(side ? 'black' : 'red', false);
    pen.disc(...center(at), cell * 0.43, onRole('black', false));
    pen.outline(around(at, 0.86), ink, 1, cell * 0.43);
    pen.outline(around(at, 0.74), ink, 1, cell * 0.37);
    pen.text(name, ...center(at), cell * 0.48, ink);
  });
  if (chosen === null) return;
  const accent = roleColor('done', p.dark);
  pen.outline(around(chosen, 0.94), accent, 3, cell * 0.47);
  for (const at of targets) {
    if (view.pieces[at]) pen.outline(around(at, 0.94), roleColor('fail', p.dark), 3, cell * 0.47);
    else pen.disc(...center(at), cell * 0.13, accent);
  }
}
