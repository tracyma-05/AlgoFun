import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Category, Entry } from '../src/engine/types.ts';
import { covered, daysIn, weekdayOf } from '../src/lib/board.ts';
import { cellAt, fitGrid, moved, squareAt } from '../src/lib/grid.ts';
import { Catalog, countOf, pathOf } from '../src/lib/catalog.ts';
import { times } from '../src/lib/format.ts';

const entry = (id: string, name: string, english: string, summary: string): Entry => ({ id, name, english, summary, facts: [], sections: [] });
const categories: Category[] = [
  { id: 'sort', name: '排序', summary: '', groups: [{ name: '交换', entries: [entry('sort.bubble', '冒泡排序', 'Bubble sort', '相邻的比较'), entry('sort.quick', '快速排序', 'Quicksort', '选一个基准')] }] },
  { id: 'graph', name: '图与几何', summary: '', groups: [{ name: '遍历', entries: [entry('graph.bfs', '广度优先', 'BFS', '像冒泡一样一层层')] }] },
];

test('a search finds names first, then what is said about them', () => {
  const catalog = new Catalog(categories);
  const ids = (query: string) => catalog.search(query).map(({ entry }) => entry.id);
  assert.deepEqual(ids('冒泡'), ['sort.bubble', 'graph.bfs']);
  assert.deepEqual(ids('  QUICK '), ['sort.quick']);
  assert.deepEqual(ids('排序 基准'), ['sort.quick']);
  assert.deepEqual(ids('nothing'), []);
  assert.equal(ids('').length, 3);
});

test('everything in the catalog has a path', () => {
  const catalog = new Catalog(categories);
  assert.equal(pathOf('sort.bubble'), '/sort/bubble');
  assert.equal(catalog.find('graph.bfs')?.category.id, 'graph');
  assert.equal(catalog.find('graph.none'), undefined);
  assert.equal(countOf(categories[0]), 2);
});

test('a zoom is short to read', () => {
  assert.deepEqual([1, 1.25, 1234.4, 3.2e9].map(times), ['1×', '1.25×', '1234×', '3.2e9×']);
});

test('dates of the calendar puzzle', () => {
  assert.deepEqual([1, 2, 4, 12].map(daysIn), [31, 29, 30, 31]);
  assert.equal(weekdayOf(12, 27, 2026), 0);
  assert.equal(weekdayOf(2, 29, 2026), undefined);
  assert.equal(weekdayOf(2, 29, 2028), 2);
});

test('a piece does not stick out of the board', () => {
  const form = [[0, 0], [0, 1], [1, 1]] as const;
  assert.deepEqual(covered(form, 6, 6), [54, 55, 63]);
  assert.equal(covered(form, 7, 0), null);
  assert.equal(covered(form, 0, 7), null);
  assert.equal(covered(form, -1, 0), null);
});

test('squares of a board are found where they are painted, and arrows stay on it', () => {
  const grid = fitGrid({ width: 500, height: 380 }, 9, 60);
  for (let at = 0; at < 81; at++) {
    const { x, y, w, h } = squareAt(grid, at);
    assert.equal(cellAt(grid, [x + w / 2, y + h / 2]), at);
  }
  assert.equal(cellAt(grid, [1, 1]), null);
  assert.deepEqual(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'x'].map((key) => moved(0, key, 5)), [0, 1, 0, 5, null]);
  assert.deepEqual(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].map((key) => moved(24, key, 5)), [23, 24, 19, 24]);
  assert.deepEqual(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].map((key) => moved(89, key, 9, 10)), [88, 89, 80, 89]);
  const tall = fitGrid({ width: 500, height: 380 }, 9, 60, 10);
  for (let at = 0; at < 90; at++) {
    const { x, y, w, h } = squareAt(tall, at);
    assert.equal(cellAt(tall, [x + w / 2, y + h / 2]), at);
  }
});
