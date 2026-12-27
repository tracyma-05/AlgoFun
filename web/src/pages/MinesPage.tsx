import { useEffect, useRef, useState } from 'react';
import { Button, useMediaQuery, type Theme } from '@mui/material';
import { Amount, Choice, Toolbar } from '../components/controls.tsx';
import { Note, type Tone } from '../components/FilmParts.tsx';
import { Stage } from '../components/Stage.tsx';
import { call, close, freshSeed } from '../engine/index.ts';
import type { MinesAct, MinesView, Place, Role } from '../engine/types.ts';
import { onRole, roleColor, tint, type Palette } from '../lib/colors.ts';
import { usePresses } from '../lib/gestures.ts';
import { usePalette } from '../lib/hooks.ts';
import type { Pen, Rect } from '../pictures/pen.ts';
import type { PageProps } from './props.ts';

const MARGIN = 12;
const LARGEST_FIELD = 40;
/** For a finger. */
const SMALLEST_FIELD = 21;
/** Around the first field that is opened nothing lies. */
const FREE = 9;

type Level = 'easy' | 'middle' | 'hard' | 'own';
interface Size {
  rows: number;
  columns: number;
  mines: number;
}
const LEVELS: Record<Exclude<Level, 'own'>, Size> = {
  easy: { rows: 9, columns: 9, mines: 10 },
  middle: { rows: 16, columns: 16, mines: 40 },
  hard: { rows: 16, columns: 30, mines: 99 },
};
const NAMES = [['easy', '初级'], ['middle', '中级'], ['hard', '高级'], ['own', '自定义']] as const;
const NEAR: readonly (Role | null)[] = [null, 'low', 'path', 'fail', 'pivot', 'active', 'other'];

const describe = (field: string) => (field === '.' ? '未打开' : field === 'f' ? '已插旗' : field === '*' ? '地雷' : field === 'x' ? '插错的旗' : `周围 ${field} 个雷`);

function layout({ width, height }: { width: number; height: number }, { rows, columns }: Size) {
  const field = Math.min(LARGEST_FIELD, Math.max(1, Math.min((width - 2 * MARGIN) / columns, (height - 2 * MARGIN) / rows)));
  return { field, x: (width - field * columns) / 2, y: (height - field * rows) / 2 };
}

/** Minesweeper, with the pointer or the keyboard. */
export default function MinesPage({ page }: PageProps<'mines'>) {
  const isNarrow = useMediaQuery((theme: Theme) => theme.breakpoints.down('md'), { noSsr: true });
  const palette = usePalette();
  const [level, setLevel] = useState<Level>('easy');
  const [size, setSize] = useState(LEVELS.easy);
  const [round, setRound] = useState(0);
  const [view, setView] = useState<MinesView | null>(null);
  const [seconds, setSeconds] = useState(0);
  /** The field the keyboard is at. Shown once it is used. */
  const [cursor, setCursor] = useState({ at: 0, isShown: false });
  const game = useRef<number | null>(null);
  const placed = useRef({ field: 1, x: 0, y: 0 });

  useEffect(() => {
    const it = call('mines', { ...size, seed: freshSeed() });
    game.current = it;
    setView(call('minesDo', { mines: it, act: { do: 'look' } }));
    setCursor({ at: Math.floor(size.rows / 2) * size.columns + Math.floor(size.columns / 2), isShown: false });
    setSeconds(0);
    return () => {
      game.current = null;
      close(it);
    };
  }, [size, round]);

  const isTicking = view?.started === true && view.state === 'playing';
  useEffect(() => {
    if (!isTicking) return;
    const timer = setInterval(() => setSeconds((s) => s + 1), 1000);
    return () => clearInterval(timer);
  }, [isTicking, round]);

  const act = (act: MinesAct) => game.current !== null && setView(call('minesDo', { mines: game.current, act }));
  const restart = () => setRound(round + 1);
  const pick = (to: Level) => {
    setLevel(to);
    if (to === 'own') return;
    const { rows, columns, mines } = LEVELS[to];
    // A tall screen has more room for rows.
    setSize(isNarrow ? { rows: columns, columns: rows, mines } : { rows, columns, mines });
  };
  const change = (part: Partial<Size>) => {
    const to = { ...size, ...part };
    setSize({ ...to, mines: Math.min(to.mines, to.rows * to.columns - FREE) });
  };

  const fieldAt = ([x, y]: Place) => {
    if (!view) return null;
    const { field, x: left, y: top } = placed.current;
    const [column, row] = [Math.floor((x - left) / field), Math.floor((y - top) / field)];
    return column >= 0 && row >= 0 && column < view.columns && row < view.rows ? row * view.columns + column : null;
  };
  const press = (what: 'open' | 'flag') => (at: Place) => {
    const field = fieldAt(at);
    if (field === null) return;
    setCursor({ at: field, isShown: false });
    act({ do: what, at: field });
  };
  const touches = usePresses({ tap: press('open'), second: press('flag') });

  const onKey = (key: string) => {
    if (!view) return false;
    const { at } = cursor;
    const { columns } = view;
    const move = (allowed: boolean, by: number) => setCursor({ at: allowed ? at + by : at, isShown: true });
    if (key === 'ArrowLeft') move(at % columns > 0, -1);
    else if (key === 'ArrowRight') move(at % columns < columns - 1, 1);
    else if (key === 'ArrowUp') move(at >= columns, -columns);
    else if (key === 'ArrowDown') move(at + columns < view.fields.length, columns);
    else if (key === ' ' || key === 'Enter') act({ do: 'open', at });
    else if (key.toLowerCase() === 'f') act({ do: 'flag', at });
    else if (key.toLowerCase() === 'n') restart();
    else return false;
    if (!key.startsWith('Arrow')) setCursor({ at, isShown: true });
    return true;
  };

  const [tone, text]: [Tone, string] =
    view?.state === 'won' ? ['done', `全部找出来了，用了 ${seconds} 秒`]
    : view?.state === 'lost' ? ['problem', '踩到地雷了']
    : ['step', '左键打开，右键或长按插旗；点已打开的数字，旗子够了就打开周围。键盘：方向键移动，空格打开，F 插旗，N 重来'];
  const [row, column] = [Math.floor(cursor.at / size.columns) + 1, (cursor.at % size.columns) + 1];
  const aside = view && `剩余 ${view.mines - view.flags} · ${seconds} 秒`;
  return (
    <>
      <Toolbar>
        <Choice label="难度" value={level} options={NAMES} onChange={pick} width={100} />
        {level === 'own' && (
          <>
            <Amount label="行" value={size.rows} min={page.minSide} max={page.maxSide} step={1} width={90} onChange={(rows) => change({ rows })} />
            <Amount label="列" value={size.columns} min={page.minSide} max={page.maxSide} step={1} width={90} onChange={(columns) => change({ columns })} />
            <Amount label="地雷" value={size.mines} min={1} max={size.rows * size.columns - FREE} step={1} width={90} onChange={(mines) => change({ mines })} />
          </>
        )}
        <Button variant="contained" onClick={restart}>新的一局</Button>
      </Toolbar>
      <Stage
        about={`扫雷，第 ${row} 行第 ${column} 列，${describe(view?.fields[cursor.at] ?? '.')}`}
        onKey={onKey}
        touches={touches}
        touchAction="pan-y"
        height={`${Math.max(size.rows * SMALLEST_FIELD, 320) + 2 * MARGIN}px`}
        paint={(pen) => {
          if (!view) return;
          placed.current = layout(pen, view);
          paint(pen, view, placed.current, cursor.isShown ? cursor.at : null, palette);
        }}
      />
      <Note tone={tone} aside={aside}>{text}</Note>
    </>
  );
}

function paint(pen: Pen, view: MinesView, { field: size, x, y }: { field: number; x: number; y: number }, cursor: number | null, p: Palette) {
  const closed = tint(p.surface, p.text, 0.2);
  [...view.fields].forEach((field, i) => {
    const place = { x: x + (i % view.columns) * size, y: y + Math.floor(i / view.columns) * size, w: size - 1.5, h: size - 1.5 };
    const isHit = view.hit === i;
    pen.fill(place, isHit ? roleColor('fail', p.dark) : field >= '0' && field <= '9' ? p.surfaceAlt : closed, Math.min(size * 0.12, 4));
    if (field === 'f') paintFlag(pen.context, place, roleColor('fail', p.dark));
    else if (field === 'x') paintCross(pen.context, place, roleColor('fail', p.dark));
    else if (field === '*') paintMine(pen.context, place, isHit ? onRole('fail', p.dark) : p.text);
    else if (field >= '1' && field <= '9') {
      const role = NEAR[Number(field)];
      pen.text(field, place.x + place.w / 2, place.y + place.h / 2, size * 0.55, role ? roleColor(role, p.dark) : p.text);
    }
    if (cursor === i) pen.outline(place, p.text, 2, 3);
  });
}

function paintFlag(c: CanvasRenderingContext2D, { x, y, w }: Rect, color: string) {
  c.fillStyle = color;
  c.fillRect(x + w * 0.3, y + w * 0.2, w * 0.07, w * 0.6);
  c.beginPath();
  c.moveTo(x + w * 0.37, y + w * 0.2);
  c.lineTo(x + w * 0.76, y + w * 0.36);
  c.lineTo(x + w * 0.37, y + w * 0.52);
  c.fill();
}

function paintCross(c: CanvasRenderingContext2D, { x, y, w }: Rect, color: string) {
  c.strokeStyle = color;
  c.lineWidth = w * 0.1;
  c.beginPath();
  c.moveTo(x + w * 0.28, y + w * 0.28);
  c.lineTo(x + w * 0.72, y + w * 0.72);
  c.moveTo(x + w * 0.72, y + w * 0.28);
  c.lineTo(x + w * 0.28, y + w * 0.72);
  c.stroke();
}

function paintMine(c: CanvasRenderingContext2D, { x, y, w }: Rect, color: string) {
  const [middleX, middleY] = [x + w / 2, y + w / 2];
  c.fillStyle = c.strokeStyle = color;
  c.lineWidth = w * 0.07;
  c.beginPath();
  for (let i = 0; i < 4; i++) {
    const [dx, dy] = [Math.cos((i * Math.PI) / 4) * w * 0.32, Math.sin((i * Math.PI) / 4) * w * 0.32];
    c.moveTo(middleX - dx, middleY - dy);
    c.lineTo(middleX + dx, middleY + dy);
  }
  c.stroke();
  c.beginPath();
  c.arc(middleX, middleY, w * 0.22, 0, 2 * Math.PI);
  c.fill();
}
