/** What crates/algo-web takes and answers. test/engine.test.ts checks it against the real module. */

export type Role = 'plain' | 'range' | 'active' | 'other' | 'pivot' | 'low' | 'high' | 'best' | 'done' | 'path' | 'fail' | 'faint' | 'red' | 'black';
export type Legend = readonly (readonly [Role, string])[];
export type Place = readonly [number, number];
/** Left top and right bottom. */
export type World = readonly [Place, Place];

export interface Entry {
  id: string;
  name: string;
  english: string;
  summary: string;
  facts: readonly (readonly [string, string])[];
  sections: readonly (readonly [string, string])[];
}

export interface Group {
  name: string;
  entries: readonly Entry[];
}

export interface Category {
  id: string;
  name: string;
  summary: string;
  groups: readonly Group[];
}

export interface Input {
  label: string;
  value: string;
  hint: string;
}

export interface Command {
  id: string;
  label: string;
  hint: string;
}

export interface Param {
  label: string;
  min: number;
  max: number;
  step: number;
  default: number;
}

export interface Preset {
  label: string;
  values: readonly number[];
}

export type Page =
  | { kind: 'sort'; data: readonly string[]; maxCount: number; maxBound: number }
  | { kind: 'method'; inputs: readonly Input[] }
  | { kind: 'structure'; commands: readonly Command[]; demos: readonly string[]; legend: Legend }
  | { kind: 'graph'; directed: boolean; weighted: boolean; hasStart: boolean; hasTarget: boolean; sample: string }
  | { kind: 'plane'; maxPoints: number; size: Place }
  | { kind: 'fractal'; params: readonly Param[]; presets: readonly Preset[]; palettes: readonly string[]; maxZoom: number }
  | { kind: 'maze'; shapes: readonly string[]; makings: readonly (readonly [string, string])[]; solvings: readonly string[]; minSize: number; maxSize: number }
  | { kind: 'mines'; minSide: number; maxSide: number }
  | { kind: 'life'; patterns: readonly string[] }
  | { kind: 'calendar' }
  | { kind: 'lights'; minSide: number; maxSide: number }
  /** `level` is the one to begin with. */
  | { kind: 'sudoku'; levels: readonly string[]; level: number }
  | { kind: 'guess'; maxTurns: number; codes: number }
  | { kind: 'gomoku'; side: number; levels: readonly string[]; level: number }
  | { kind: 'xiangqi'; rows: number; columns: number; levels: readonly string[]; level: number }
  | { kind: 'go'; sides: readonly number[]; komi: number; levels: readonly string[]; level: number };

export type PageOf<K extends Page['kind']> = Extract<Page, { kind: K }>;

export interface Panel {
  title: string;
  look: 'bars' | 'grid';
  columns: number;
  columnHeads: readonly string[];
  rowHeads: readonly string[];
  /** Every this many rows and columns a stronger line separates the cells; 0 for none. */
  block: number;
}

export interface Opened {
  film: number;
  len: number;
  legend: Legend;
  result: string;
  panels?: readonly Panel[];
  /** Comparisons and writes of the whole run. */
  totals: readonly [number, number];
  /** Has room for every step. */
  world?: World;
  /** Has room for the last step. */
  rest?: World;
}

/** A number, a character, or nothing. */
export type Cell = number | string | null;

export interface TraceStep {
  note: string;
  counts: readonly [number, number];
  cells: readonly (readonly Cell[])[];
  /** Panel, role, from and to. Later ones lie over earlier ones. */
  marks: readonly (readonly [number, Role, number, number])[];
}

export interface Node {
  id: number;
  at: Place;
  /** A cell is a part of the box behind it: only its text and highlight are drawn. */
  shape: 'circle' | 'box' | 'cell';
  width: number;
  text: string;
  /** Small, next to the node. */
  tag?: string;
  role: Role;
  /** A second highlight around the node. */
  ring?: Role;
}

export interface Edge {
  from: number;
  to: number;
  text?: string;
  role: Role;
  arrow: boolean;
  dashed: boolean;
  /** How far right of the middle of `from` it starts. */
  offset: number;
}

export interface SceneStep {
  note: string;
  nodes: readonly Node[];
  edges: readonly Edge[];
}

export type Step = TraceStep | SceneStep;

export interface Shot {
  id: string;
  params: readonly number[];
  offset: Place;
  zoom: number;
  width: number;
  height: number;
  background: readonly [number, number, number];
  palette: number;
  samples: number;
}

export interface LifeView {
  /** `1` is alive; row after row. */
  cells: string;
  generation: number;
  count: number;
}

export type LifeAct = { do: 'look' | 'step' | 'clear' } | { do: 'place'; pattern: number } | { do: 'set'; row: number; column: number; alive: boolean } | { do: 'scatter'; seed: number };

export interface MinesView {
  rows: number;
  columns: number;
  mines: number;
  flags: number;
  started: boolean;
  state: 'playing' | 'won' | 'lost';
  hit: number | null;
  /** `.` closed, `f` flagged, a digit when open; when it is over also `*` for a mine and `x` for a wrong flag. */
  fields: string;
}

export type MinesAct = { do: 'look' } | { do: 'open' | 'flag'; at: number };

/** `month` and `day` count from 1, `weekday` from 0 for Sunday. */
export interface Day {
  month: number;
  day: number;
  weekday: number;
}

export interface Lying {
  piece: number;
  /** Numbers on the board of 8 × 8, row after row. */
  cells: readonly number[];
}

export interface CalendarView {
  labels: readonly (string | null)[];
  marks: readonly number[];
  owners: readonly (number | null)[];
  free: readonly number[];
  pieces: readonly Lying[];
  /** Rows and columns of the cells of each piece, as it is turned now. */
  forms: readonly (readonly Place[])[];
  solved: boolean;
  lifted: readonly [number, Place] | null;
}

export type CalendarAct =
  | { do: 'look' | 'undo' | 'clear' }
  | { do: 'place'; piece: number; row: number; column: number }
  | { do: 'lift'; row: number; column: number }
  | { do: 'rotate' | 'flip'; piece: number }
  | { do: 'show'; pieces: readonly Lying[] };

export interface LightsView {
  side: number;
  /** `1` is lit; row after row. */
  lamps: string;
  presses: number;
  done: boolean;
  /** The fewest lamps that have to be pressed from here. */
  solution: readonly number[];
}

export type LightsAct = { do: 'look' | 'restart' } | { do: 'press'; at: number };

export interface SudokuView {
  /** Rows, columns and digits. */
  side: number;
  /** Rows and columns of a block. */
  block: number;
  /** 0 is an empty cell. */
  digits: readonly number[];
  given: readonly boolean[];
  clashes: readonly boolean[];
  /** Bit `d` for a note of digit `d`. */
  notes: readonly number[];
  blanks: number;
  solved: boolean;
  canUndo: boolean;
  /** The step that was just done, or the digit that is wrong. */
  hint: { at: number; wrong: boolean; why: string } | null;
}

export type SudokuAct = { do: 'look' | 'undo' | 'clear' | 'solve' | 'hint' } | { do: 'set' | 'note'; at: number; digit: number };

export interface GuessView {
  turns: readonly { guess: string; right: number; moved: number; left: number }[];
  /** How many codes fit all answers. */
  left: number;
  state: 'playing' | 'won' | 'lost';
  /** Only told when it is over. */
  secret: string | null;
  /** What the computer guesses, and the answers that are possible. */
  next: string | null;
  answers: readonly (readonly [right: number, moved: number])[];
  advice: string | null;
}

export type GuessAct = { do: 'look' | 'undo' | 'advise' } | { do: 'guess'; code: string } | { do: 'answer'; right: number; moved: number };

export interface GomokuView {
  /** The stones that won. */
  line: readonly number[];
  over: boolean;
}

export interface GomokuThought {
  at: number;
  /** The moves that were compared. */
  considered: readonly number[];
  depth: number;
  positions: number;
  pruned: number;
}

/** From one cell to another. */
export type XiangqiMove = readonly [from: number, to: number];

export interface XiangqiView {
  /** The name of the piece on each cell, and its side: 0 for red. */
  pieces: readonly (readonly [name: string, side: number] | null)[];
  /** Every move that is allowed now. */
  legal: readonly XiangqiMove[];
  check: boolean;
  /** The last move as it is written in books. */
  name: string | null;
  /** Without a winner it is a draw. */
  outcome: { winner: number | null; why: string } | null;
}

export interface XiangqiThought {
  at: XiangqiMove;
  depth: number;
  positions: number;
  pruned: number;
}

/** A cell, or nothing for a pass. */
export type GoMove = number | null;

export interface GoView {
  /** 0 for black, 1 for white. */
  stones: readonly (number | null)[];
  /** How many stones each player has taken. */
  taken: readonly [number, number];
  over: boolean;
}

export interface GoThought {
  at: GoMove;
  /** The moves that were tried most. */
  considered: readonly number[];
  /** Random games, and the share of them that were won. */
  games: number;
  won: number;
}

export interface GoCount {
  /** Nothing for cells between both players. */
  owners: readonly (number | null)[];
  dead: readonly number[];
  cells: readonly [number, number];
  /** How far black is ahead, in points. */
  lead: number;
}

/** Each call with what it takes and what it answers. */
export interface Calls {
  catalog: [object, readonly Category[]];
  page: [{ id: string }, Page];
  close: [{ handle: number }, boolean];
  step: [{ film: number; at: number }, Step];
  sort: [{ id: string; data: number; count: number; bound: number; seed: number }, Opened];
  method: [{ id: string; values: readonly string[] }, Opened];
  structure: [{ id: string }, number];
  structureRun: [{ structure: number; command: string; argument: string }, Opened & { summary: string }];
  structureDemo: [{ structure: number; demo: number }, Opened & { summary: string }];
  structureClear: [{ structure: number }, Opened & { summary: string }];
  graph: [
    { id: string; text: string; start: number; target: number; places: readonly Place[] },
    Opened & { vertices: number; places: readonly Place[]; field: World; start: number; target: number; problem: string | null },
  ];
  graphMove: [{ film: number; vertex: number; to: Place }, null];
  graphRandom: [{ id: string; seed: number }, string];
  plane: [{ id: string; points: readonly Place[] }, Opened & { problem: string | null }];
  planeRandom: [{ count: number; seed: number }, readonly Place[]];
  /** Width, height, and pixels per world unit without zoom. The picture itself is in `Engine.pixels`. */
  fractal: [Shot, readonly [number, number, number]];
  maze: [{ shape: number; size: number; making: number; seed: number }, Opened & { maze: number }];
  mazeSolve: [{ maze: number; solving: number; fog: boolean }, Opened];
  life: [{ rows: number; columns: number }, number];
  lifeDo: [{ life: number; act: LifeAct }, LifeView];
  mines: [{ rows: number; columns: number; mines: number; seed: number }, number];
  minesDo: [{ mines: number; act: MinesAct }, MinesView];
  calendar: [{ withWeek: boolean; date: Day }, number];
  calendarDo: [{ calendar: number; act: CalendarAct }, CalendarView];
  calendarSolve: [{ withWeek: boolean; date: Day; pieces: readonly Lying[]; limit: number }, readonly (readonly Lying[])[]];
  lights: [{ side: number; seed: number }, number];
  lightsDo: [{ lights: number; act: LightsAct }, LightsView];
  sudoku: [{ level: number; seed: number }, number];
  sudokuDo: [{ sudoku: number; act: SudokuAct }, SudokuView];
  guess: [{ computer: boolean; seed: number }, number];
  guessDo: [{ guess: number; act: GuessAct }, GuessView];
  gomoku: [{ moves: readonly number[] }, GomokuView];
  gomokuThink: [{ moves: readonly number[]; level: number; seed: number }, GomokuThought];
  xiangqi: [{ moves: readonly XiangqiMove[] }, XiangqiView];
  xiangqiThink: [{ moves: readonly XiangqiMove[]; level: number; seed: number }, XiangqiThought];
  go: [{ side: number; moves: readonly GoMove[] }, GoView];
  goThink: [{ side: number; moves: readonly GoMove[]; level: number; seed: number }, GoThought];
  goJudge: [{ side: number; moves: readonly GoMove[] }, GoCount];
}

export type CallName = keyof Calls;
