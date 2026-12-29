import { onRole, roleColor, tint, type Palette } from '../lib/colors.ts';
import { squareAt, type Grid } from '../lib/grid.ts';
import type { Pen } from './pen.ts';

const RADIUS = 0.43;

/** The board and the stones of five in a row and Go. Black has 0, white 1. */
export class Stones {
  readonly #pen: Pen;
  readonly #grid: Grid;
  readonly #palette: Palette;

  constructor(pen: Pen, grid: Grid, palette: Palette) {
    this.#pen = pen;
    this.#grid = grid;
    this.#palette = palette;
  }

  center(at: number) {
    const { x, y, w, h } = squareAt(this.#grid, at);
    return [x + w / 2, y + h / 2] as const;
  }

  /** Lines that cross in the middle of the cells, and marks where some of them cross. */
  board(stars: readonly number[]) {
    const { x, y, cell, side } = this.#grid;
    const p = this.#palette;
    this.#pen.fill({ x, y, w: cell * side, h: cell * side }, tint(p.surface, roleColor('best', p.dark), 0.35), 6);
    const length = cell * (side - 1);
    for (let i = 0; i < side; i++) {
      this.#pen.fill({ x: x + cell / 2, y: y + cell * (i + 0.5) - 0.5, w: length, h: 1 }, p.muted);
      this.#pen.fill({ x: x + cell * (i + 0.5) - 0.5, y: y + cell / 2, w: 1, h: length }, p.muted);
    }
    stars.forEach((at) => this.#pen.disc(...this.center(at), Math.max(cell * 0.08, 1.5), p.muted));
  }

  /** A faded stone is one that was taken off at the end. */
  stone(at: number, player: number, isFaded = false) {
    const context = this.#pen.context;
    context.globalAlpha = isFaded ? 0.35 : 1;
    this.#pen.disc(...this.center(at), this.#grid.cell * RADIUS, player ? onRole('black', false) : roleColor('black', false));
    context.globalAlpha = 1;
    this.#ring(at, this.#palette.muted, 1);
  }

  /** Marks the last stone. */
  last(at: number, player: number) {
    this.#pen.disc(...this.center(at), this.#grid.cell * 0.12, roleColor('active', player === 0));
  }

  /** Marks a stone that won. */
  winner(at: number) {
    this.#ring(at, roleColor('done', this.#palette.dark), Math.max(this.#grid.cell * 0.1, 2));
  }

  /** Marks a cell that the computer thought about. */
  thought(at: number) {
    this.#pen.disc(...this.center(at), this.#grid.cell * 0.16, roleColor('range', this.#palette.dark));
  }

  /** Marks a cell that counts for a player. */
  owned(at: number, player: number) {
    const [x, y] = this.center(at);
    const size = this.#grid.cell * 0.32;
    const place = { x: x - size / 2, y: y - size / 2, w: size, h: size };
    this.#pen.fill(place, player ? onRole('black', false) : roleColor('black', false), 1);
    this.#pen.outline(place, this.#palette.muted, 1, 1);
  }

  cursor(at: number) {
    this.#pen.outline(squareAt(this.#grid, at), this.#palette.text, 2, 3);
  }

  #ring(at: number, color: string, width: number) {
    const [x, y] = this.center(at);
    const radius = this.#grid.cell * RADIUS;
    this.#pen.outline({ x: x - radius, y: y - radius, w: 2 * radius, h: 2 * radius }, color, width, radius);
  }
}
