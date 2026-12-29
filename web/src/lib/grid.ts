import type { Place } from '../engine/types.ts';
import type { Rect } from '../pictures/pen.ts';

const MARGIN = 12;

/** Where the squares of a board are, for painting and for the pointer. */
export interface Grid {
  x: number;
  y: number;
  cell: number;
  /** Columns. */
  side: number;
  rows: number;
}

export const NO_GRID: Grid = { x: 0, y: 0, cell: 1, side: 0, rows: 0 };

/** As large as there is room for, in the middle. */
export function fitGrid({ width, height }: { width: number; height: number }, side: number, largest: number, rows = side): Grid {
  const cell = Math.min(largest, Math.max(1, Math.min((width - 2 * MARGIN) / side, (height - 2 * MARGIN) / rows)));
  return { cell, side, rows, x: (width - cell * side) / 2, y: (height - cell * rows) / 2 };
}

export const squareAt = ({ x, y, cell, side }: Grid, at: number): Rect => ({ x: x + (at % side) * cell, y: y + Math.floor(at / side) * cell, w: cell, h: cell });

export function cellAt({ x, y, cell, side, rows }: Grid, [left, top]: Place) {
  const [column, row] = [Math.floor((left - x) / cell), Math.floor((top - y) / cell)];
  return column >= 0 && row >= 0 && column < side && row < rows ? row * side + column : null;
}

/** Where an arrow key leads, or nothing for another key. */
export function moved(cursor: number, key: string, side: number, rows = side) {
  const [row, column] = [Math.floor(cursor / side), cursor % side];
  if (key === 'ArrowLeft') return column > 0 ? cursor - 1 : cursor;
  if (key === 'ArrowRight') return column < side - 1 ? cursor + 1 : cursor;
  if (key === 'ArrowUp') return row > 0 ? cursor - side : cursor;
  if (key === 'ArrowDown') return row < rows - 1 ? cursor + side : cursor;
  return null;
}

export const placeName = (at: number, side: number) => `第 ${Math.floor(at / side) + 1} 行第 ${(at % side) + 1} 列`;
