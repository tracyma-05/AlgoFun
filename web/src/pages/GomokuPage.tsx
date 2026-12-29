import { useRef, useState } from 'react';
import { Note, type Tone } from '../components/FilmParts.tsx';
import { Stage } from '../components/Stage.tsx';
import { VersusBar } from '../components/VersusBar.tsx';
import type { Palette } from '../lib/colors.ts';
import { usePresses } from '../lib/gestures.ts';
import { GomokuGame } from '../lib/gomoku.ts';
import { cellAt, fitGrid, moved, NO_GRID, placeName, type Grid } from '../lib/grid.ts';
import { usePalette, useVersus } from '../lib/hooks.ts';
import { useStore } from '../lib/store.ts';
import type { Pen } from '../pictures/pen.ts';
import { Stones } from '../pictures/stones.ts';
import type { PageProps } from './props.ts';

const LARGEST_CELL = 46;
const HELP = '轮到你了，先连成五个的赢。键盘：方向键移动，空格落子，U 悔棋，N 新的一局';

function message(game: GomokuGame, isThoughtShown: boolean): [Tone, string] {
  if (game.problem) return ['problem', game.problem];
  // Whoever would be next has lost.
  if (game.view.line.length) return game.isMyTurn ? ['problem', '电脑连成了五个，再来一局吧'] : ['done', '你赢了！'];
  if (game.view.over) return ['done', '棋盘下满了，平局'];
  if (game.isBusy) return ['step', '电脑在想……'];
  const { thought } = game;
  if (isThoughtShown && thought && thought.positions > 0) return ['step', `电脑看了 ${thought.depth} 步、${thought.positions} 个局面，剪掉 ${thought.pruned} 个分支；圆点是比较过的走法`];
  return ['step', HELP];
}

export default function GomokuPage({ page: { side, levels, level } }: PageProps<'gomoku'>) {
  const palette = usePalette();
  const game = useVersus(() => new GomokuGame(level));
  const { moves } = useStore(game);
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
      <VersusBar game={game} levels={levels} first="黑" isThoughtShown={isThoughtShown} onThought={setThoughtShown} />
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
  const stones = new Stones(pen, grid, p);
  stones.board([[3, 3], [3, 11], [7, 7], [11, 3], [11, 11]].map(([row, column]) => row * grid.side + column));
  if (isThoughtShown) thought?.considered.forEach((at) => at !== thought.at && stones.thought(at));
  moves.forEach((at, i) => {
    stones.stone(at, i % 2);
    if (view.line.includes(at)) stones.winner(at);
    if (i === moves.length - 1) stones.last(at, i % 2);
  });
  if (cursor !== null) stones.cursor(cursor);
}
