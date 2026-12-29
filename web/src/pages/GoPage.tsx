import { useRef, useState } from 'react';
import { Button } from '@mui/material';
import { Segments } from '../components/controls.tsx';
import { Note, type Tone } from '../components/FilmParts.tsx';
import { Stage } from '../components/Stage.tsx';
import { VersusBar } from '../components/VersusBar.tsx';
import type { Palette } from '../lib/colors.ts';
import { usePresses } from '../lib/gestures.ts';
import { GoGame } from '../lib/go.ts';
import { cellAt, fitGrid, moved, NO_GRID, placeName, type Grid } from '../lib/grid.ts';
import { usePalette, useVersus } from '../lib/hooks.ts';
import { useStore } from '../lib/store.ts';
import type { Pen } from '../pictures/pen.ts';
import { Stones } from '../pictures/stones.ts';
import type { PageProps } from './props.ts';

const LARGEST_CELL = 60;
const HELP = '轮到你了，围住的地盘大的赢。键盘：方向键移动，空格落子，P 停一手，U 悔棋，N 新的一局';

function message(game: GoGame, komi: number, isThoughtShown: boolean): [Tone, string] {
  const { count, moves, thought } = game;
  if (game.problem) return ['problem', game.problem];
  if (count) {
    const [black, white] = count.cells;
    const hasWon = count.lead > 0 !== game.isSecond;
    const result = `黑 ${black} 子，白 ${white} 子，黑贴 ${komi / 2} 子：${count.lead > 0 ? '黑' : '白'}胜 ${Math.abs(count.lead) / 2} 子`;
    return [hasWon ? 'done' : 'problem', `${result}，${hasWon ? '你赢了！' : '电脑赢了'}`];
  }
  if (game.isBusy) return ['step', game.isOver ? '正在数子……' : '电脑在想……'];
  if (moves.at(-1) === null) return ['step', '电脑停一手：它认为没有要下的地方了。你也停一手就数子'];
  if (isThoughtShown && thought && thought.games > 0) return ['step', `电脑随机试下了 ${thought.games} 局，这一手赢了 ${Math.round(thought.won * 100)}%；圆点是试得最多的走法`];
  return ['step', HELP];
}

/** The rows and columns where a board has marks. */
function stars(side: number) {
  const lines = side === 9 ? [2, 6] : side === 13 ? [3, 9] : [3, 9, 15];
  const crossings = lines.flatMap((row) => lines.map((column) => row * side + column));
  return lines.length === 2 ? [...crossings, (side * side - 1) / 2] : crossings;
}

/** Go against the computer, with the pointer or the keyboard. */
export default function GoPage({ page: { sides, komi, levels, level } }: PageProps<'go'>) {
  const palette = usePalette();
  const game = useVersus(() => new GoGame(level, sides[0]));
  const { moves, side, view, isMyTurn, isOver } = useStore(game);
  const [isThoughtShown, setThoughtShown] = useState(false);
  const [cursor, setCursor] = useState({ at: (sides[0] ** 2 - 1) / 2, isShown: false });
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
    } else if (key.toLowerCase() === 'p') game.play(null);
    else if (key.toLowerCase() === 'u' || key === 'Backspace') game.undo();
    else if (key.toLowerCase() === 'n') game.start();
    else return false;
    return true;
  };
  const resize = (to: number) => {
    setCursor({ at: (to * to - 1) / 2, isShown: false });
    game.setSide(to);
  };

  const stone = view.stones[cursor.at];
  const last = moves.at(-1);
  const about = `围棋，${placeName(cursor.at, side)}，${stone === null ? '空' : stone ? '白子' : '黑子'}${last === undefined ? '' : last === null ? '，最后一步是停一手' : `，最后一步在${placeName(last, side)}`}`;
  const [tone, text] = message(game, komi, isThoughtShown);
  return (
    <>
      <VersusBar
        game={game}
        levels={levels}
        first="黑"
        isThoughtShown={isThoughtShown}
        onThought={setThoughtShown}
        before={<Segments label="棋盘" value={String(side)} options={sides.map((side) => [String(side), `${side} 路`] as const)} onChange={(to) => resize(Number(to))} />}
        buttons={<Button color="inherit" variant="outlined" disabled={!isMyTurn || isOver} onClick={() => game.play(null)}>停一手</Button>}
      />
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
      <Note tone={tone} aside={`提子 黑 ${view.taken[0]} 白 ${view.taken[1]} · 第 ${moves.length} 手`}>{text}</Note>
    </>
  );
}

function paint(pen: Pen, { moves, view, thought, count }: GoGame, grid: Grid, isThoughtShown: boolean, cursor: number | null, p: Palette) {
  const stones = new Stones(pen, grid, p);
  stones.board(stars(grid.side));
  if (isThoughtShown) thought?.considered.forEach((at) => view.stones[at] === null && stones.thought(at));
  view.stones.forEach((player, at) => {
    const isDead = count?.dead.includes(at) ?? false;
    if (player !== null) stones.stone(at, player, isDead);
    const owner = count?.owners[at] ?? null;
    if (owner !== null && (player === null || isDead)) stones.owned(at, owner);
  });
  const last = moves.at(-1);
  if (typeof last === 'number') stones.last(last, (moves.length - 1) % 2);
  if (cursor !== null) stones.cursor(cursor);
}
