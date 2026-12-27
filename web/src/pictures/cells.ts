import type { Cell, Panel, Role, TraceStep } from '../engine/types.ts';
import { onRole, roleColor, tint, type Palette } from '../lib/colors.ts';
import type { Pen, Rect } from './pen.ts';

const MARGIN = 16;
const GAP = 14;
const TITLE = 22;
const HEADS = 18;
const LARGEST_CELL = 44;
const TEXT = 15;
const SMALL_TEXT = 12;

/** What the numbers in the cells of a maze mean; `tile` in crates/algo-game/src/maze.rs. */
const TILE = { wall: 1, road: 2, seen: 3, path: 4, fog: 5 } as const;

export interface Table {
  rows: number;
  columns: number;
}

/** How large the cells of all tables are, and how much room each panel of bars gets. `fixed` is the height of titles and gaps. */
export function layout(width: number, height: number, tables: readonly Table[], bars: number, heads: number, fixed: number) {
  const columns = Math.max(1, ...tables.map((t) => t.columns));
  const rows = Math.max(1, tables.reduce((sum, t) => sum + t.rows, 0));
  const free = Math.max(height - fixed, 0);
  // Next to bars, tables are secondary.
  const share = bars > 0 ? 0.45 : 1;
  const cell = Math.min(LARGEST_CELL, Math.max(1, Math.min((width - heads) / columns, (free * share) / rows)));
  const used = tables.length ? cell * rows : 0;
  return { cell, bars: bars ? (free - used) / bars : 0 };
}

const numberOf = (cell: Cell) => (typeof cell === 'number' ? cell : 0);
const textOf = (cell: Cell) => (cell === null ? '' : String(cell));

export function paintCells(pen: Pen, panels: readonly Panel[], step: TraceStep, isMaze: boolean, p: Palette) {
  const [width, height] = [pen.width - 2 * MARGIN, pen.height - 2 * MARGIN];
  if (width < 20 || height < 20) return;
  const isTitled = !isMaze && (panels.length > 1 || panels.some((panel) => panel.look === 'grid'));
  const title = (panel: Panel) => (isTitled && panel.title ? TITLE : 0);
  const rowsOf = (i: number) => Math.ceil(step.cells[i].length / Math.max(panels[i].columns, 1));
  let fixed = GAP * (panels.length - 1);
  let heads = 0;
  let bars = 0;
  const tables: Table[] = [];
  panels.forEach((panel, i) => {
    fixed += title(panel);
    if (panel.look === 'bars') {
      bars++;
      return;
    }
    tables.push({ rows: rowsOf(i), columns: panel.columns });
    if (panel.columnHeads.length) fixed += HEADS;
    for (const head of panel.rowHeads) heads = Math.max(heads, pen.measure(head, SMALL_TEXT) + 10);
  });
  heads = Math.min(heads, width * 0.4);
  const sizes = layout(width, height, tables, bars, heads, fixed);
  const widest = Math.max(0, ...tables.map((t) => t.columns * sizes.cell)) + heads;
  const left = MARGIN + (bars ? 0 : (width - widest) / 2);
  const tall = fixed + tables.reduce((sum, t) => sum + t.rows * sizes.cell, 0) + sizes.bars * bars;
  let top = MARGIN + Math.max(0, (height - tall) / 2);
  // The bars of the working memory have the scale of the array.
  const highest = Math.max(1, ...step.cells[0].map(numberOf));

  panels.forEach((panel, i) => {
    const cells = step.cells[i];
    const roles = new Array<Role>(cells.length).fill('plain');
    for (const [at, role, from, to] of step.marks) if (at === i) roles.fill(role, from, to);
    if (title(panel)) {
      pen.text(panel.title, left, top + TITLE / 2 - 3, 13, p.muted, 'left', width);
      top += TITLE;
    }
    if (panel.look === 'bars') {
      paintBars(pen, cells, roles, highest, { x: MARGIN, y: top, w: width, h: sizes.bars }, p);
      top += sizes.bars;
    } else if (isMaze) {
      paintMaze(pen, cells, roles, panel.columns, left, top, sizes.cell, p);
      top += rowsOf(i) * sizes.cell;
    } else {
      const { cell } = sizes;
      const [x, y] = [left + heads, top + (panel.columnHeads.length ? HEADS : 0)];
      panel.columnHeads.forEach((head, c) => pen.text(head, x + (c + 0.5) * cell, top + HEADS / 2, SMALL_TEXT, p.muted, 'center', cell - 1));
      panel.rowHeads.forEach((head, r) => pen.text(head, x - 8, y + (r + 0.5) * cell, SMALL_TEXT, p.muted, 'right', heads - 8));
      paintTable(pen, panel, cells, roles, x, y, cell, p);
      top = y + rowsOf(i) * cell;
    }
    top += GAP;
  });
}

function paintBars(pen: Pen, cells: readonly Cell[], roles: readonly Role[], scale: number, room: Rect, p: Palette) {
  const highest = Math.max(scale, ...cells.map(numberOf));
  const step = Math.min(room.w / Math.max(cells.length, 1), 60);
  const left = room.x + (room.w - step * cells.length) / 2;
  const gap = step >= 5 ? Math.min(step * 0.18, 5) : 0;
  const isNumbered = step >= 18;
  const tall = room.h - (isNumbered ? 18 : 0);
  cells.forEach((cell, i) => {
    if (cell === null) return;
    const value = numberOf(cell);
    const h = Math.max((Math.max(value, 0) / highest) * tall, 1);
    const bar = { x: left + i * step + gap / 2, y: room.y + room.h - h, w: step - gap, h };
    pen.fill(bar, roleColor(roles[i], p.dark), step >= 8 ? 2 : 0);
    if (isNumbered) pen.text(String(value), bar.x + bar.w / 2, bar.y - 9, SMALL_TEXT, p.muted, 'center', step - 1);
  });
}

function paintTable(pen: Pen, panel: Panel, cells: readonly Cell[], roles: readonly Role[], x: number, y: number, cell: number, p: Palette) {
  const columns = Math.max(panel.columns, 1);
  const rows = Math.ceil(cells.length / columns);
  const text = Math.min(cell * 0.42, TEXT);
  // Lines between small cells would cover them.
  const line = cell >= 7 ? 1 : 0;
  if (line) pen.fill({ x: x - 1, y: y - 1, w: columns * cell + 1, h: rows * cell + 1 }, p.border);
  cells.forEach((value, i) => {
    const role = roles[i];
    const place = { x: x + (i % columns) * cell, y: y + Math.floor(i / columns) * cell, w: cell - line, h: cell - line };
    const color = roleColor(role, p.dark);
    const [ground, ink] =
      role === 'plain' ? [p.surface, p.text]
      : role === 'faint' ? [p.surfaceAlt, p.faint]
      : role === 'range' ? [tint(p.surface, color, 0.3), p.text]
      : [color, onRole(role, p.dark)];
    pen.fill(place, ground);
    if (text >= 5.5 && value !== null) pen.text(textOf(value), place.x + place.w / 2, place.y + place.h / 2, value === '♛' ? cell * 0.7 : text, ink, 'center', cell - 4);
  });
  if (!panel.block) return;
  for (let c = 0; c <= columns; c += panel.block) pen.fill({ x: x + c * cell - 1.5, y: y - 1, w: 2, h: rows * cell + 1 }, p.muted);
  for (let r = 0; r <= rows; r += panel.block) pen.fill({ x: x - 1, y: y + r * cell - 1.5, w: columns * cell + 1, h: 2 }, p.muted);
}

function mazeColors(p: Palette): Partial<Record<number, string>> {
  return {
    [TILE.wall]: tint(p.surface, p.text, 0.62),
    [TILE.road]: p.surfaceAlt,
    [TILE.seen]: tint(p.surface, roleColor('range', p.dark), 0.5),
    [TILE.path]: roleColor('best', p.dark),
    [TILE.fog]: tint(p.surface, p.text, 0.2),
  };
}

/** Neighbors of the same color are one rectangle: a large maze has ten thousand cells. */
function paintMaze(pen: Pen, cells: readonly Cell[], roles: readonly Role[], columns: number, x: number, y: number, cell: number, p: Palette) {
  const colors = mazeColors(p);
  const ratio = globalThis.devicePixelRatio || 1;
  // Whole device pixels, or there would be seams between the rectangles.
  const snap = (v: number) => Math.round(v * ratio) / ratio;
  const colorAt = (i: number) => (roles[i] === 'plain' ? colors[numberOf(cells[i])] : roleColor(roles[i], p.dark));
  for (let row = 0; row * columns < cells.length; row++) {
    const [top, bottom] = [snap(y + row * cell), snap(y + (row + 1) * cell)];
    let from = 0;
    while (from < columns) {
      const color = colorAt(row * columns + from);
      let to = from + 1;
      while (to < columns && colorAt(row * columns + to) === color) to++;
      const left = snap(x + from * cell);
      if (color) pen.fill({ x: left, y: top, w: snap(x + to * cell) - left, h: bottom - top }, color);
      from = to;
    }
  }
}

