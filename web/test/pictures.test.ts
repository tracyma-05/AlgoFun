import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Node, SceneStep } from '../src/engine/types.ts';
import { LIGHT } from '../src/lib/colors.ts';
import { layout } from '../src/pictures/cells.ts';
import { boundsOf, edgeEnds, Nodes } from '../src/pictures/nodes.ts';
import type { Pen } from '../src/pictures/pen.ts';

const node = (id: number, x: number, y: number, more: Partial<Node> = {}): Node => ({ id, at: [x, y], shape: 'circle', width: 0.8, text: '', role: 'plain', ...more });

/** Takes everything and draws nothing. */
const pen = (width: number, height: number) => {
  const nothing: unknown = new Proxy(() => 10, { get: (_, name) => (name === 'globalAlpha' ? 1 : nothing), set: () => true });
  return { width, height, context: nothing, text() {}, fill() {}, outline() {}, measure: () => 10 } as unknown as Pen;
};

test('tables fit into the picture, next to bars as well', () => {
  const alone = layout(800, 600, [{ rows: 40, columns: 100 }], 0, 0, 0);
  assert.ok(alone.cell * 100 <= 800 && alone.cell * 40 <= 600);
  const both = layout(800, 600, [{ rows: 4, columns: 10 }], 2, 0, 50);
  assert.ok(Math.abs(both.cell * 4 + both.bars * 2 + 50 - 600) < 1e-9);
  assert.equal(layout(800, 600, [{ rows: 1, columns: 1 }], 0, 0, 0).cell, 44, 'a single cell does not fill the picture');
});

test('edges end at the outlines of their nodes', () => {
  const [from, to] = [node(1, 0, 0), node(2, 4, 0, { shape: 'box', width: 2 })];
  assert.deepEqual(edgeEnds({ offset: 0 }, [from, from.at], [to, to.at], false), [[0.4, 0], [3, 0]]);
  assert.equal(edgeEnds({ offset: 0 }, [from, [0, 0]], [to, [0.5, 0]], false), null, 'nodes that touch have no line between them');
  const there = edgeEnds({ offset: 0 }, [from, [0, 0]], [from, [4, 0]], true)!;
  const back = edgeEnds({ offset: 0 }, [from, [4, 0]], [from, [0, 0]], true)!;
  assert.ok(there[0][1] !== back[0][1], 'arrows in both directions do not cover each other');
});

test('nodes are found where they are drawn, also after the view was moved', () => {
  const scene: SceneStep = { note: '', nodes: [node(7, 0, 0), node(9, 3, 1)], edges: [] };
  const nodes = new Nodes();
  nodes.show(scene, 0, 0);
  const p = pen(640, 480);
  assert.equal(nodes.paint(p, LIGHT, 0), false);
  const place = (id: number) => {
    const at = scene.nodes.find((n) => n.id === id)!.at;
    const [origin, unit] = [nodes.units([0, 0])!, 1 / (nodes.units([1, 0])![0] - nodes.units([0, 0])![0])];
    return [(at[0] - origin[0]) * unit, (at[1] - origin[1]) * unit] as const;
  };
  assert.equal(nodes.nodeAt(place(7)), 7);
  const before = nodes.units([500, 100])!;
  nodes.zoom(2, [500, 100]);
  nodes.paint(p, LIGHT, 0);
  const after = nodes.units([500, 100])!;
  assert.ok(Math.abs(before[0] - after[0]) < 1e-9 && Math.abs(before[1] - after[1]) < 1e-9, 'the place under the pointer stays');
  nodes.pan(30, -20);
  nodes.paint(p, LIGHT, 0);
  assert.equal(nodes.nodeAt(place(9)), 9);
  assert.ok(nodes.isViewMoved);
  nodes.resetView();
  assert.ok(!nodes.isViewMoved);
});

test('nodes glide to their next place and come to rest', () => {
  const nodes = new Nodes();
  const p = pen(640, 480);
  nodes.show({ note: '', nodes: [node(1, 0, 0), node(2, 5, 0)], edges: [] }, 0, 0);
  nodes.paint(p, LIGHT, 0);
  nodes.show({ note: '', nodes: [node(1, 2, 0), node(2, 5, 0), node(3, 0, 0)], edges: [] }, 1000, 0);
  assert.equal(nodes.paint(p, LIGHT, 100), true);
  assert.equal(nodes.paint(p, LIGHT, 400), false);
  nodes.show({ note: '', nodes: [node(1, 0, 0)], edges: [] }, 20, 500);
  assert.equal(nodes.paint(p, LIGHT, 500), false, 'fast steps do not move');
});

test('the bounds have room for whole nodes', () => {
  assert.deepEqual(boundsOf([node(1, 0, 0), node(2, 2, 1, { width: 2 })]), [[-0.4, -0.4], [3, 1.4]]);
  assert.equal(boundsOf([]), undefined);
});
