import { useRef, useState } from 'react';
import { Button } from '@mui/material';
import UndoRounded from '@mui/icons-material/UndoRounded';
import { Buttons, Choice, Pad, PadButton, Toolbar } from '../components/controls.tsx';
import { Note, type Tone } from '../components/FilmParts.tsx';
import { Stage, Tool } from '../components/Stage.tsx';
import { call, freshSeed } from '../engine/index.ts';
import type { SudokuAct, SudokuView } from '../engine/types.ts';
import { roleColor, tint, type Palette } from '../lib/colors.ts';
import { useGame } from '../lib/game.ts';
import { usePresses } from '../lib/gestures.ts';
import { cellAt, fitGrid, moved, NO_GRID, placeName, squareAt, type Grid } from '../lib/grid.ts';
import { usePalette } from '../lib/hooks.ts';
import type { Pen } from '../pictures/pen.ts';
import type { PageProps } from './props.ts';

const LARGEST_CELL = 100;
const LARGEST_BOARD = 540;
const help = (side: number) => `每行、每列、每宫都是 1–${side}。键盘：方向键移动，1–${side} 填写，退格擦掉，M 笔记，H 提示，U 撤销，N 新的一局`;

const digitsOf = ({ side }: SudokuView) => Array.from({ length: side }, (_, i) => i + 1);

const noted = (view: SudokuView, at: number) => digitsOf(view).filter((digit) => (view.notes[at] >> digit) & 1);

function describe(view: SudokuView, at: number) {
  const digit = view.digits[at];
  if (digit === 0) return noted(view, at).length ? `笔记 ${noted(view, at).join('、')}` : '空格';
  return `${digit}${view.given[at] ? '，题目给出' : view.clashes[at] ? '，有冲突' : ''}`;
}

/** Sudoku to play, with the pointer or the keyboard. */
export default function SudokuPage({ page }: PageProps<'sudoku'>) {
  const palette = usePalette();
  const [level, setLevel] = useState(page.level);
  const [cursor, setAt] = useState(40);
  /** Digits are written small. */
  const [isNoting, setNoting] = useState(false);
  const grid = useRef(NO_GRID);
  const { view, act, restart } = useGame<SudokuAct, SudokuView>(
    () => call('sudoku', { level, seed: freshSeed() }),
    (sudoku, act) => call('sudokuDo', { sudoku, act }),
    { do: 'look' },
  );

  const side = view?.side ?? 9;
  /** The board may have become smaller. */
  const at = Math.min(cursor, side * side - 1);

  /** The same digit again takes it away. */
  const write = (digit: number) => {
    if (!view) return;
    if (isNoting && digit > 0) act({ do: 'note', at, digit });
    else act({ do: 'set', at, digit: view.digits[at] === digit ? 0 : digit });
  };
  const giveHint = () => {
    const hint = act({ do: 'hint' })?.hint;
    if (hint) setAt(hint.at);
  };
  const touches = usePresses({
    tap(place) {
      const to = cellAt(grid.current, place);
      if (to !== null) setAt(to);
    },
    second() {},
  });
  const onKey = (key: string) => {
    const to = moved(at, key, side);
    if (to !== null) setAt(to);
    else if (/^\d$/.test(key)) write(Number(key));
    else if (key === 'Backspace' || key === 'Delete') write(0);
    else if (key.toLowerCase() === 'm') setNoting(!isNoting);
    else if (key.toLowerCase() === 'h') giveHint();
    else if (key.toLowerCase() === 'u') act({ do: 'undo' });
    else if (key.toLowerCase() === 'n') restart();
    else return false;
    return true;
  };

  const hint = view?.hint;
  const [tone, text]: [Tone, string] = view?.solved ? ['done', '全部填对了'] : hint ? [hint.wrong ? 'problem' : 'step', hint.why] : ['step', help(side)];
  return (
    <>
      <Toolbar>
        <Choice
          label="难度"
          value={level}
          options={page.levels.map((name, i) => [i, name] as const)}
          onChange={(to) => {
            setLevel(to);
            restart();
          }}
        />
        <Buttons>
          <Button color="inherit" variant="outlined" onClick={giveHint} disabled={view?.solved}>提示一步</Button>
          <Tool label="撤销一步（U）" icon={<UndoRounded />} disabled={!view?.canUndo} onClick={() => act({ do: 'undo' })} />
          <Button color="inherit" variant="outlined" onClick={() => act({ do: 'clear' })}>清空</Button>
          <Button color="inherit" variant="outlined" onClick={() => act({ do: 'solve' })}>求解</Button>
          <Button variant="contained" onClick={restart}>新的一局</Button>
        </Buttons>
      </Toolbar>
      <Stage
        about={`数独，${placeName(at, side)}，${view ? describe(view, at) : '空格'}`}
        onKey={onKey}
        touches={touches}
        touchAction="pan-y"
        height="min(70dvh, 100vw)"
        paint={(pen) => {
          if (!view) return;
          grid.current = fitGrid(pen, side, Math.min(LARGEST_CELL, LARGEST_BOARD / side));
          paint(pen, view, grid.current, at, palette);
        }}
      />
      <Pad label="填写">
        {view && digitsOf(view).map((digit) => (
          <PadButton key={digit} isFaded={view.digits.filter((d) => d === digit).length === side} onClick={() => write(digit)}>{digit}</PadButton>
        ))}
        <PadButton onClick={() => write(0)}>擦掉</PadButton>
        <PadButton isOn={isNoting} onClick={() => setNoting(!isNoting)}>笔记</PadButton>
      </Pad>
      <Note tone={tone} aside={view && `还剩 ${view.blanks} 格`}>{text}</Note>
    </>
  );
}

function paint(pen: Pen, view: SudokuView, grid: Grid, cursor: number, p: Palette) {
  const { cell } = grid;
  const { side, block } = view;
  const fail = roleColor('fail', p.dark);
  const chosen = view.digits[cursor];
  view.digits.forEach((digit, at) => {
    const place = squareAt(grid, at);
    const isNear = Math.floor(at / side) === Math.floor(cursor / side) || at % side === cursor % side;
    const ground = view.clashes[at] ? tint(p.surface, fail, 0.2) : digit > 0 && digit === chosen ? tint(p.surface, p.accent, 0.25) : isNear ? p.surfaceAlt : p.surface;
    pen.fill(place, ground);
    pen.outline(place, p.borderStrong, 0.5);
    const [x, y] = [place.x + cell / 2, place.y + cell / 2];
    if (digit > 0) pen.text(String(digit), x, y, cell * 0.55, view.given[at] ? p.text : view.clashes[at] ? fail : roleColor('low', p.dark));
    else noted(view, at).forEach((d) => pen.text(String(d), place.x + (cell * (((d - 1) % block) * 2 + 1)) / (2 * block), place.y + (cell * (Math.floor((d - 1) / block) * 2 + 1)) / (2 * block), cell * 0.26, p.muted));
  });
  for (let i = 0; i < side; i++) {
    const corner = (Math.floor(i / block) * side + (i % block)) * block;
    pen.outline({ ...squareAt(grid, corner), w: cell * block, h: cell * block }, p.text, 1.5);
  }
  pen.outline(squareAt(grid, cursor), view.hint ? roleColor('active', p.dark) : p.accent, 3, 2);
}
