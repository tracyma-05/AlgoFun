import type { CalendarAct, CalendarView, Day, Lying, Place, Role } from '../engine/types.ts';
import { Background, Stopped } from '../engine/background.ts';
import { call, close } from '../engine/index.ts';
import type { Tone } from '../components/FilmParts.tsx';
import { covered, daysIn, SIDE, today, weekdayOf } from './board.ts';
import { roleColor, tint, type Palette } from './colors.ts';
import { inset, type Pen, type Rect } from '../pictures/pen.ts';
import { Signal, Store } from './store.ts';

const MARGIN = 20;
const LARGEST_CELL = 64;
const LONGEST_PIECE = 4;
/** Hardly anyone looks through more. */
const MAX_SOLUTIONS = 2000;
const COLORS: readonly Role[] = ['range', 'active', 'done', 'pivot', 'best', 'other', 'high', 'low', 'fail', 'plain'];

/** A piece in the hand. */
interface Held {
  piece: number;
  /** The cell of the piece that is held. */
  grip: Place;
  /** With the button down; it is let go where the button comes up. */
  isDragged: boolean;
}

/** Where board and tray are. `small` is the size of a cell in the tray. */
interface Places {
  board: Place;
  cell: number;
  tray: Place;
  columns: number;
  small: number;
}

/** The calendar puzzle: pieces go from the tray to the board with the pointer or the keyboard. */
export class CalendarGame extends Store {
  /** The hand moved: only the picture is different. */
  readonly hand = new Signal();
  readonly #background = new Background();
  #calendar: number | null = null;
  withWeek = true;
  date = today();
  view: CalendarView | null = null;
  held: Held | null = null;
  #pointer: Place | null = null;
  /** Where the keyboard would put the held piece. */
  #cursor: Place = [0, 0];
  #isByKeyboard = false;
  solutions: readonly (readonly Lying[])[] = [];
  #shown = 0;
  message: readonly [Tone, string] | null = null;
  #places: Places = { board: [0, 0], cell: 1, tray: [0, 0], columns: 1, small: 1 };

  open() {
    this.dispose();
    this.#calendar = call('calendar', { withWeek: this.withWeek, date: this.date });
    this.held = null;
    this.#act({ do: 'look' });
    this.#touched();
  }

  dispose() {
    this.#background.dispose();
    if (this.#calendar !== null) close(this.#calendar);
    this.#calendar = null;
  }

  #act(act: CalendarAct) {
    if (this.#calendar === null) return;
    this.view = call('calendarDo', { calendar: this.#calendar, act });
    this.changed();
  }

  /** Something about the puzzle changed: what was found before no longer belongs to it. */
  #touched() {
    this.#background.stop();
    this.solutions = [];
    this.message = this.view?.solved ? ['done', '拼好了！'] : null;
    this.changed();
  }

  setKind(withWeek: boolean) {
    this.withWeek = withWeek;
    this.open();
  }

  setDate(date: Partial<Day>) {
    const { month, day } = { ...this.date, ...date };
    const fitting = Math.min(day, daysIn(month));
    this.date = { month, day: fitting, weekday: date.weekday ?? weekdayOf(month, fitting) ?? this.date.weekday };
    this.open();
  }

  get left() {
    return this.view ? this.view.forms.length - this.view.pieces.length : 0;
  }

  #isPlaced(piece: number) {
    return this.view?.pieces.some((lying) => lying.piece === piece) ?? false;
  }

  solve() {
    if (!this.view) return;
    this.held = null;
    this.message = ['step', '正在找所有的解……'];
    this.changed();
    this.#background.run({ solve: { withWeek: this.withWeek, date: this.date, pieces: this.view.pieces, limit: MAX_SOLUTIONS } }).then(
      (result) => {
        if ('error' in result) this.message = ['problem', result.error];
        else if ('solutions' in result && result.solutions.length) {
          this.solutions = result.solutions;
          this.showSolution(0);
        } else this.message = ['problem', '从现在的摆法出发没有解，拿走几块再试'];
        this.changed();
      },
      (error: unknown) => {
        if (error instanceof Stopped) return;
        this.message = ['problem', String(error)];
        this.changed();
      },
    );
  }

  /** `by` steps from the one that is shown. */
  turnTo(by: number) {
    this.showSolution(this.#shown + by);
  }

  showSolution(i: number) {
    const n = this.solutions.length;
    this.#shown = (i + n) % n;
    this.message = ['done', `第 ${this.#shown + 1} 个解，共 ${n}${n === MAX_SOLUTIONS ? ' 或更多' : ''} 个`];
    this.held = null;
    this.#act({ do: 'show', pieces: this.solutions[this.#shown] });
  }

  undo() {
    if (!this.view?.pieces.length) return;
    this.#act({ do: 'undo' });
    this.#touched();
  }

  clear() {
    this.held = null;
    this.#act({ do: 'clear' });
    this.#touched();
  }

  turn(how: 'rotate' | 'flip') {
    if (!this.held) return;
    this.#act({ do: how, piece: this.held.piece });
    this.held = { ...this.held, grip: this.view!.forms[this.held.piece][0] };
    this.changed();
  }

  #hold(piece: number, grip: Place, isDragged: boolean) {
    this.held = { piece, grip, isDragged };
    this.changed();
  }

  /** The next piece that is not on the board. */
  #holdNext(step: 1 | -1) {
    if (!this.view) return;
    const n = this.view.forms.length;
    const from = this.held?.piece ?? (step === 1 ? n - 1 : 0);
    for (let i = 1; i <= n; i++) {
      const piece = (from + step * i + n * i) % n;
      if (!this.#isPlaced(piece)) return this.#hold(piece, this.view.forms[piece][0], false);
    }
  }

  #cellAt([x, y]: Place): Place | null {
    const { board, cell } = this.#places;
    const [row, column] = [Math.floor((y - board[1]) / cell), Math.floor((x - board[0]) / cell)];
    return row >= 0 && column >= 0 && row < SIDE && column < SIDE ? [row, column] : null;
  }

  /** The left top of a piece in the tray. */
  #trayPlace(piece: number): Place {
    const { tray, columns, small } = this.#places;
    const step = small * (LONGEST_PIECE + 0.4);
    return [tray[0] + (piece % columns) * step, tray[1] + Math.floor(piece / columns) * step];
  }

  #trayPieceAt([x, y]: Place): readonly [number, Place] | null {
    const forms = this.view?.forms ?? [];
    for (let piece = 0; piece < forms.length; piece++) {
      if (this.#isPlaced(piece)) continue;
      const [left, top] = this.#trayPlace(piece);
      const [row, column] = [Math.floor((y - top) / this.#places.small), Math.floor((x - left) / this.#places.small)];
      if (row < 0 || column < 0 || row >= LONGEST_PIECE || column >= LONGEST_PIECE) continue;
      // A click beside a thin piece is meant for it, too.
      return [piece, forms[piece].find(([r, c]) => r === row && c === column) ?? forms[piece][0]];
    }
    return null;
  }

  /** Where the held piece would go. */
  #aim() {
    if (!this.held || !this.view) return null;
    const at = this.#isByKeyboard ? this.#cursor : this.#pointer && this.#cellAt(this.#pointer);
    if (!at) return null;
    const [row, column] = [at[0] - this.held.grip[0], at[1] - this.held.grip[1]];
    const cells = covered(this.view.forms[this.held.piece], row, column);
    return cells && { piece: this.held.piece, row, column, cells, fits: cells.every((cell) => this.view!.free.includes(cell)) };
  }

  #drop() {
    const aim = this.#aim();
    if (!aim?.fits) return;
    this.held = null;
    this.#act({ do: 'place', piece: aim.piece, row: aim.row, column: aim.column });
    this.#touched();
  }

  onDown(at: Place) {
    this.#pointer = at;
    this.#isByKeyboard = false;
    const inTray = this.#trayPieceAt(at);
    if (inTray) return this.#hold(...inTray, true);
    const cell = this.#cellAt(at);
    if (!cell) {
      this.held = null;
      return this.changed();
    }
    if (this.held) return this.#drop();
    this.#act({ do: 'lift', row: cell[0], column: cell[1] });
    const lifted = this.view?.lifted;
    if (!lifted) return;
    this.#touched();
    this.#hold(...lifted, true);
  }

  onMove(at: Place) {
    this.#pointer = at;
    this.#isByKeyboard = false;
    if (this.held) this.hand.emit();
  }

  onUp() {
    if (!this.held?.isDragged) return;
    this.#drop();
    // Still in the hand: the next click puts it down.
    if (this.held) this.held = { ...this.held, isDragged: false };
    this.changed();
  }

  readonly onKey = (key: string) => {
    const [row, column] = this.#cursor;
    const last = SIDE - 1;
    const lower = key.toLowerCase();
    let isByKeyboard = true;
    if (key === 'ArrowLeft') this.#cursor = [row, Math.max(column - 1, 0)];
    else if (key === 'ArrowRight') this.#cursor = [row, Math.min(column + 1, last)];
    else if (key === 'ArrowUp') this.#cursor = [Math.max(row - 1, 0), column];
    else if (key === 'ArrowDown') this.#cursor = [Math.min(row + 1, last), column];
    else if (lower === 'n' || key === ']') this.#holdNext(1);
    else if (lower === 'p' || key === '[') this.#holdNext(-1);
    else if (key === ' ' || key === 'Enter') this.#drop();
    else if (lower === 'r' || lower === 'f') {
      this.turn(lower === 'r' ? 'rotate' : 'flip');
      isByKeyboard = this.#isByKeyboard;
    } else if (key === 'Backspace' || lower === 'u') this.undo();
    else if (key === 'Escape' && this.held) this.held = null;
    else return false;
    this.#isByKeyboard = isByKeyboard;
    this.changed();
    return true;
  };

  /** For screen readers. */
  get about() {
    const place = this.#isByKeyboard ? `，在第 ${this.#cursor[0] + 1} 行第 ${this.#cursor[1] + 1} 列` : '';
    const inHand = this.held ? `，拿着第 ${this.held.piece + 1} 块` : '';
    return `日历拼图，${this.date.month} 月 ${this.date.day} 日，还有 ${this.left} 块没有放${inHand}${place}。N 换一块，R 旋转，F 翻转，方向键移动，空格放下`;
  }

  #arrange(width: number, height: number, pieces: number) {
    const [w, h] = [Math.max(width - 2 * MARGIN, 1), Math.max(height - 2 * MARGIN, 1)];
    const isBeside = w > h * 1.05;
    const cell = Math.min((isBeside ? Math.min(w * 0.52, h) : Math.min(w, h * 0.6)) / SIDE, LARGEST_CELL);
    const board = cell * SIDE;
    const [trayW, trayH] = isBeside ? [w - board - 2 * MARGIN, h] : [w, h - board - MARGIN];
    const step = LONGEST_PIECE + 0.4;
    const fits = (columns: number) => Math.min(trayW / (columns * step), trayH / (Math.ceil(pieces / columns) * step), cell * 0.72);
    let columns = 1;
    for (let c = 2; c <= pieces; c++) if (fits(c) >= fits(columns)) columns = c;
    const small = fits(columns);
    const used = columns * step * small;
    const centered = (width: number) => MARGIN + Math.max((w - width) / 2, 0);
    const middle = (height: number) => MARGIN + (isBeside ? Math.max((h - height) / 2, 0) : 0);
    const top = middle(board);
    const trayTop = Math.min(top, middle(Math.ceil(pieces / columns) * step * small));
    const left = centered(isBeside ? board + 2 * MARGIN + used : board);
    const tray: Place = isBeside ? [left + board + 2 * MARGIN, trayTop] : [centered(used), top + board + MARGIN];
    this.#places = { board: [left, top], cell, tray, columns, small };
  }

  paint(pen: Pen, p: Palette) {
    const { view, held } = this;
    if (!view) return;
    this.#arrange(pen.width, pen.height, view.forms.length);
    const { board, cell, small } = this.#places;
    const at = (i: number): Rect => ({ x: board[0] + (i % SIDE) * cell, y: board[1] + Math.floor(i / SIDE) * cell, w: cell, h: cell });
    view.labels.forEach((label, i) => {
      if (label === null) return;
      const place = at(i);
      const owner = view.owners[i];
      const isMarked = view.marks.includes(i);
      pen.fill(inset(place, 0.5), owner !== null ? roleColor(COLORS[owner], p.dark) : isMarked ? tint(p.surface, p.accent, 0.22) : p.surfaceAlt);
      if (owner === null) pen.text(label, place.x + cell / 2, place.y + cell / 2, Math.min(cell * 0.32, 17), p.text, 'center', cell - 6);
      if (isMarked) pen.outline(inset(place, 2), p.accent, 2, 4);
    });
    this.#paintSeams(pen, p, at);
    const aim = this.#aim();
    if (aim) {
      const color = roleColor(aim.fits ? 'done' : 'fail', p.dark);
      for (const i of aim.cells) {
        pen.context.globalAlpha = 0.45;
        pen.fill(inset(at(i), 1), color, 3);
        pen.context.globalAlpha = 1;
        pen.outline(inset(at(i), 1), color, 2, 3);
      }
    }
    const paintPiece = (piece: number, [x, y]: Place, size: number) => {
      for (const [row, column] of view.forms[piece]) pen.fill(inset({ x: x + column * size, y: y + row * size, w: size, h: size }, 0.5), roleColor(COLORS[piece], p.dark), 2);
    };
    for (let piece = 0; piece < view.forms.length; piece++) {
      if (this.#isPlaced(piece)) continue;
      const corner = this.#trayPlace(piece);
      if (held?.piece === piece) {
        const side = small * (LONGEST_PIECE + 0.2);
        const place = { x: corner[0] - small * 0.1, y: corner[1] - small * 0.1, w: side, h: side };
        pen.fill(place, p.accentSoft, 6);
        pen.outline(place, p.accent, 1.5, 6);
      }
      paintPiece(piece, corner, small);
    }
    if (held?.isDragged && this.#pointer && !this.#isByKeyboard) {
      pen.context.globalAlpha = 0.75;
      paintPiece(held.piece, [this.#pointer[0] - (held.grip[1] + 0.5) * cell, this.#pointer[1] - (held.grip[0] + 0.5) * cell], cell);
      pen.context.globalAlpha = 1;
    }
  }

  /** Lines where one piece ends and the next begins, so that colors are not all there is to tell them apart. */
  #paintSeams(pen: Pen, p: Palette, at: (i: number) => Rect) {
    const owners = this.view?.owners ?? [];
    const c = pen.context;
    c.strokeStyle = p.surface;
    c.lineWidth = 3;
    c.beginPath();
    owners.forEach((owner, i) => {
      if (owner === null) return;
      const { x, y, w, h } = at(i);
      const [right, below] = [i % SIDE < SIDE - 1 ? owners[i + 1] : null, owners[i + SIDE] ?? null];
      if (right !== null && right !== owner) {
        c.moveTo(x + w, y);
        c.lineTo(x + w, y + h);
      }
      if (below !== null && below !== owner) {
        c.moveTo(x, y + h);
        c.lineTo(x + w, y + h);
      }
    });
    c.stroke();
  }
}
