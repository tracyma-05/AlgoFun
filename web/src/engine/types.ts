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
  | { kind: 'calendar' };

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
}

export type CallName = keyof Calls;
