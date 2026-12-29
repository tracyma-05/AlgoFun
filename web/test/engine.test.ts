import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { before, test } from 'node:test';
import { Engine, Refusal } from '../src/engine/engine.ts';
import type { Opened, Role } from '../src/engine/types.ts';
import { ROLES } from '../src/lib/colors.ts';

let engine: Engine;
before(async () => {
  const file = readFileSync(new URL('../src/engine/algo.wasm', import.meta.url));
  assert.ok(file.length > 0, 'run "npm run wasm" first');
  engine = await Engine.start(await WebAssembly.compile(file));
});

/** Looks at a run from both ends and closes it. */
function watch(opened: Opened) {
  assert.ok(opened.len > 0);
  assert.ok(opened.legend.every(([role]) => role in ROLES));
  for (const at of [opened.len - 1, 0]) {
    const step = engine.call('step', { film: opened.film, at });
    assert.equal(typeof step.note, 'string');
    if ('cells' in step) {
      assert.equal(step.cells.length, opened.panels?.length);
      assert.ok(step.marks.every(([panel, role, from, to]) => role in ROLES && from <= to && to <= step.cells[panel].length));
    } else assert.ok([...step.nodes, ...step.edges].every(({ role }: { role: Role }) => role in ROLES));
  }
  assert.ok(engine.call('close', { handle: opened.film }));
}

function open(id: string) {
  const page = engine.call('page', { id });
  switch (page.kind) {
    case 'sort':
      return watch(engine.call('sort', { id, data: 0, count: 40, bound: 60, seed: 4_000_000_000 }));
    case 'method':
      return watch(engine.call('method', { id, values: page.inputs.map((input) => input.value) }));
    case 'structure': {
      const structure = engine.call('structure', { id });
      page.demos.forEach((_, demo) => watch(engine.call('structureDemo', { structure, demo })));
      watch(engine.call('structureClear', { structure }));
      return void engine.call('close', { handle: structure });
    }
    case 'graph':
      return watch(engine.call('graph', { id, text: page.sample, start: 0, target: 2 ** 31, places: [] }));
    case 'plane':
      return watch(engine.call('plane', { id, points: engine.call('planeRandom', { count: 24, seed: 1 }) }));
    case 'fractal': {
      const params = page.params.map((param) => param.default);
      const [width, height, fit] = engine.call('fractal', { id, params, offset: [0, 0], zoom: 1, width: 60, height: 40, background: [255, 255, 255], palette: 0, samples: 1 });
      const pixels = engine.pixels(width, height);
      assert.deepEqual([pixels.length, fit > 0], [60 * 40 * 4, true]);
      return assert.ok(pixels.some((v) => v !== 255), 'something is drawn');
    }
    case 'maze': {
      const run = engine.call('maze', { shape: 0, size: page.minSize, making: 0, seed: 1 });
      watch(engine.call('mazeSolve', { maze: run.maze, solving: 1, fog: true }));
      engine.call('close', { handle: run.maze });
      return watch(run);
    }
    case 'mines': {
      const mines = engine.call('mines', { rows: 9, columns: 9, mines: 10, seed: 1 });
      const view = engine.call('minesDo', { mines, act: { do: 'open', at: 0 } });
      assert.deepEqual([view.fields.length, view.started, view.hit], [81, true, null]);
      return void engine.call('close', { handle: mines });
    }
    case 'life': {
      const life = engine.call('life', { rows: 20, columns: 20 });
      assert.equal(engine.call('lifeDo', { life, act: { do: 'place', pattern: 0 } }).cells.length, 400);
      return void engine.call('close', { handle: life });
    }
    case 'calendar': {
      const calendar = engine.call('calendar', { withWeek: true, date: { month: 2, day: 29, weekday: 6 } });
      const view = engine.call('calendarDo', { calendar, act: { do: 'look' } });
      assert.deepEqual([view.labels.length, view.owners.length, view.marks.length, view.forms.length], [64, 64, 3, 10]);
      return void engine.call('close', { handle: calendar });
    }
    case 'lights': {
      const lights = engine.call('lights', { side: page.maxSide, seed: 1 });
      let view = engine.call('lightsDo', { lights, act: { do: 'look' } });
      assert.equal(view.lamps.length, page.maxSide ** 2);
      for (const at of view.solution) view = engine.call('lightsDo', { lights, act: { do: 'press', at } });
      assert.ok(view.done);
      return void engine.call('close', { handle: lights });
    }
    case 'sudoku': {
      const sudoku = engine.call('sudoku', { level: page.levels.length - 1, seed: 1 });
      const before = engine.call('sudokuDo', { sudoku, act: { do: 'look' } });
      const { hint, digits, canUndo } = engine.call('sudokuDo', { sudoku, act: { do: 'hint' } });
      assert.ok(hint && !hint.wrong && canUndo && before.digits[hint.at] === 0 && digits[hint.at] > 0);
      assert.deepEqual([before.side, before.block, before.given.length, before.clashes.length, before.notes.length], [9, 3, 81, 81, 81]);
      engine.call('close', { handle: sudoku });
      const small = engine.call('sudoku', { level: 0, seed: 1 });
      const { side, block, digits: few } = engine.call('sudokuDo', { sudoku: small, act: { do: 'look' } });
      assert.deepEqual([side, block, few.length, page.levels[page.level]], [4, 2, 16, '入门']);
      return void engine.call('close', { handle: small });
    }
    case 'guess': {
      const guess = engine.call('guess', { computer: true, seed: 1 });
      let view = engine.call('guessDo', { guess, act: { do: 'look' } });
      assert.equal(view.left, page.codes);
      while (view.state === 'playing') {
        const [right, moved] = view.answers[0];
        view = engine.call('guessDo', { guess, act: { do: 'answer', right, moved } });
      }
      assert.ok(view.turns.length < page.maxTurns);
      return void engine.call('close', { handle: guess });
    }
    case 'gomoku': {
      assert.deepEqual(engine.call('gomoku', { moves: [] }), { line: [], over: false });
      const thought = engine.call('gomokuThink', { moves: [112, 113, 127], level: page.levels.length - 1, seed: 1 });
      return assert.ok(thought.at < page.side ** 2 && thought.considered.includes(thought.at) && thought.depth > 0);
    }
    case 'xiangqi': {
      const { pieces, legal, outcome } = engine.call('xiangqi', { moves: [] });
      assert.deepEqual([pieces.length, legal.length, outcome, page.level], [page.rows * page.columns, 44, null, 0]);
      const thought = engine.call('xiangqiThink', { moves: [legal[0]], level: page.levels.length - 1, seed: 1 });
      return assert.ok(engine.call('xiangqi', { moves: [legal[0], thought.at] }).name && thought.depth > 2);
    }
    case 'go': {
      for (const side of page.sides) {
        assert.equal(engine.call('go', { side, moves: [] }).stones.length, side ** 2);
        const thought = engine.call('goThink', { side, moves: [40, 41, 42, 43], level: 1, seed: 1 });
        assert.ok(engine.call('go', { side, moves: [40, 41, 42, 43, thought.at] }).stones[thought.at ?? 0] === 0);
      }
      assert.throws(() => engine.call('go', { side: 9, moves: [40, 40] }), Refusal);
      const { cells, lead } = engine.call('goJudge', { side: 9, moves: [40, null, null] });
      return assert.deepEqual([cells, lead], [[81, 0], 81 - page.komi]);
    }
  }
}

test('every algorithm of the catalog opens', () => {
  const ids = engine.call('catalog', {}).flatMap(({ groups }) => groups).flatMap(({ entries }) => entries).map(({ id }) => id);
  assert.ok(ids.length > 100);
  assert.equal(new Set(ids).size, ids.length);
  ids.forEach(open);
});

test('what is closed is freed', () => {
  const ids = ['sort.bubble', 'structure.avl', 'graph.dijkstra', 'fractal.mandelbrot', 'game.maze', 'game.lights', 'game.sudoku', 'game.guess', 'game.go'];
  ids.forEach(open);
  const before = engine.memory;
  for (let i = 0; i < 40; i++) ids.forEach(open);
  assert.ok(engine.memory - before <= 1024 * 1024, `${engine.memory - before} bytes more`);
});

test('a refusal has a reason and does no harm', () => {
  assert.throws(() => engine.call('graph', { id: 'graph.bfs', text: 'x', start: 0, target: 0, places: [] }), (error) => error instanceof Refusal && error.message.length > 0);
  assert.throws(() => engine.call('step', { film: 0, at: 0 }), Refusal);
  open('sort.quick');
});
