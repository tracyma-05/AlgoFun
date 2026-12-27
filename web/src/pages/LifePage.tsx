import { useEffect, useState } from 'react';
import { Button, useMediaQuery, type Theme } from '@mui/material';
import { Amount, Buttons, Picks, Toolbar } from '../components/controls.tsx';
import { Note } from '../components/FilmParts.tsx';
import { placeIn, Stage, type Touches } from '../components/Stage.tsx';
import { call, close, freshSeed } from '../engine/index.ts';
import type { LifeAct, LifeView, Place } from '../engine/types.ts';
import { roleColor, type Palette } from '../lib/colors.ts';
import { usePalette } from '../lib/hooks.ts';
import { Store, useStore } from '../lib/store.ts';
import type { Pen } from '../pictures/pen.ts';
import type { PageProps } from './props.ts';

const MARGIN = 12;
const WIDE = { rows: 64, columns: 110 };
const NARROW = { rows: 72, columns: 56 };

class Life extends Store {
  readonly rows: number;
  readonly columns: number;
  #life: number | null = null;
  #timer: ReturnType<typeof setInterval> | undefined;
  #speed = 12;
  /** What the pointer draws while it is down: living cells or empty ones. */
  #drawing: boolean | null = null;
  view: LifeView | null = null;
  /** As painted last: the size of a cell and the left top. */
  #field = { cell: 1, x: 0, y: 0 };

  constructor({ rows, columns }: typeof WIDE) {
    super();
    this.rows = rows;
    this.columns = columns;
  }

  open(pattern: number) {
    this.#life = call('life', { rows: this.rows, columns: this.columns });
    this.act({ do: 'place', pattern });
  }

  dispose() {
    this.pause();
    if (this.#life !== null) close(this.#life);
    this.#life = null;
  }

  act(act: LifeAct) {
    if (this.#life === null) return;
    this.view = call('lifeDo', { life: this.#life, act });
    this.changed();
  }

  get isRunning() {
    return this.#timer !== undefined;
  }

  get speed() {
    return this.#speed;
  }

  set speed(speed: number) {
    this.#speed = speed;
    if (this.isRunning) this.run();
    this.changed();
  }

  run() {
    this.pause();
    this.#timer = setInterval(() => this.act({ do: 'step' }), 1000 / this.#speed);
    this.changed();
  }

  pause() {
    clearInterval(this.#timer);
    this.#timer = undefined;
    this.changed();
  }

  toggle() {
    if (this.isRunning) this.pause();
    else this.run();
  }

  step() {
    this.pause();
    this.act({ do: 'step' });
  }

  readonly onKey = (key: string) => {
    if (key === ' ') this.toggle();
    else if (key === 'ArrowRight') this.step();
    else return false;
    return true;
  };

  #cellAt([x, y]: Place) {
    const { cell, x: left, y: top } = this.#field;
    const [column, row] = [Math.floor((x - left) / cell), Math.floor((y - top) / cell)];
    return column >= 0 && row >= 0 && column < this.columns && row < this.rows ? { row, column } : null;
  }

  readonly touches: Touches = {
    onPointerDown: (event) => {
      if (event.button !== 0 || !event.isPrimary) return;
      event.currentTarget.setPointerCapture(event.pointerId);
      const at = this.#cellAt(placeIn(event));
      if (!at || !this.view) return;
      this.#drawing = this.view.cells[at.row * this.columns + at.column] === '0';
      this.act({ do: 'set', ...at, alive: this.#drawing });
    },
    onPointerMove: (event) => {
      const at = this.#drawing === null || !event.isPrimary ? null : this.#cellAt(placeIn(event));
      if (at && this.#drawing !== null) this.act({ do: 'set', ...at, alive: this.#drawing });
    },
    onPointerUp: () => void (this.#drawing = null),
    onPointerCancel: () => void (this.#drawing = null),
  };

  paint(pen: Pen, p: Palette) {
    const { rows, columns } = this;
    const cell = Math.max(1, Math.min((pen.width - 2 * MARGIN) / columns, (pen.height - 2 * MARGIN) / rows));
    const [w, h] = [cell * columns, cell * rows];
    const [x, y] = [(pen.width - w) / 2, (pen.height - h) / 2];
    this.#field = { cell, x, y };
    pen.fill({ x, y, w, h }, p.surfaceAlt);
    pen.outline({ x: x - 1, y: y - 1, w: w + 2, h: h + 2 }, p.border, 1);
    const cells = this.view?.cells ?? '';
    const gap = cell >= 6 ? 1 : 0;
    const c = pen.context;
    c.fillStyle = roleColor('done', p.dark);
    c.beginPath();
    for (let i = cells.indexOf('1'); i >= 0; i = cells.indexOf('1', i + 1)) c.rect(x + (i % columns) * cell, y + Math.floor(i / columns) * cell, cell - gap, cell - gap);
    c.fill();
  }
}

function Controls({ life, patterns }: { life: Life; patterns: readonly string[] }) {
  const { isRunning, speed } = useStore(life);
  return (
    <Toolbar>
      <Buttons>
        <Button variant="contained" onClick={() => life.toggle()}>{isRunning ? '暂停' : '开始'}</Button>
        <Button color="inherit" variant="outlined" onClick={() => life.step()}>下一代</Button>
      </Buttons>
      <Amount label="每秒代数" value={speed} min={1} max={60} step={1} width={120} onChange={(to) => (life.speed = to)} />
      <Picks label="图案" options={patterns} onPick={(pattern) => life.act({ do: 'place', pattern })} />
      <Buttons>
        <Button color="inherit" variant="outlined" onClick={() => life.act({ do: 'scatter', seed: freshSeed() })}>随机</Button>
        <Button
          color="inherit"
          variant="outlined"
          onClick={() => {
            life.pause();
            life.act({ do: 'clear' });
          }}
        >
          清空
        </Button>
      </Buttons>
    </Toolbar>
  );
}

function Generation({ life }: { life: Life }) {
  const { view } = useStore(life);
  return <Note aside={view && `第 ${view.generation} 代 · ${view.count} 个活细胞`}>按住画出或擦掉细胞；上下左右的边缘是相连的</Note>;
}

/** The game of life: cells are drawn with the pointer. */
export default function LifePage({ page }: PageProps<'life'>) {
  const isNarrow = useMediaQuery((theme: Theme) => theme.breakpoints.down('md'), { noSsr: true });
  const palette = usePalette();
  const [life] = useState(() => new Life(isNarrow ? NARROW : WIDE));
  useEffect(() => {
    life.open(page.patterns.length - 1);
    return () => life.dispose();
  }, [life, page]);
  return (
    <>
      <Controls life={life} patterns={page.patterns} />
      <Stage about="生命游戏。空格开始或暂停，右方向键走一代，鼠标可以画细胞" follow={life} onKey={life.onKey} touches={life.touches} cursor="crosshair" paint={(pen) => life.paint(pen, palette)} />
      <Generation life={life} />
    </>
  );
}
