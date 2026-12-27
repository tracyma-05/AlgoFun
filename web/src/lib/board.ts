import type { Day, Place } from '../engine/types.ts';

/** Rows and columns of the calendar puzzle. */
export const SIDE = 8;

export function today(now = new Date()): Day {
  return { month: now.getMonth() + 1, day: now.getDate(), weekday: now.getDay() };
}

export const daysIn = (month: number) => (month === 2 ? 29 : [4, 6, 9, 11].includes(month) ? 30 : 31);

/** The weekday of a date in this year. Nothing for 29 February, unless it has one. */
export function weekdayOf(month: number, day: number, year = new Date().getFullYear()) {
  const date = new Date(year, month - 1, day);
  return date.getMonth() === month - 1 ? date.getDay() : undefined;
}

/** The cells of a form whose corner is at a place, or nothing if it would stick out of the board. */
export function covered(form: readonly Place[], row: number, column: number) {
  const cells: number[] = [];
  for (const [r, c] of form) {
    if (row + r < 0 || column + c < 0 || row + r >= SIDE || column + c >= SIDE) return null;
    cells.push((row + r) * SIDE + column + c);
  }
  return cells;
}
