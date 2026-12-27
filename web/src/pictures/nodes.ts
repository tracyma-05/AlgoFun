import type { Edge, Node, Place, Role, SceneStep, World } from '../engine/types.ts';
import { onRole, roleColor, tint, type Palette } from '../lib/colors.ts';
import { inset, type Pen } from './pen.ts';

const MARGIN = 34;
/** Pixels per unit. */
const LARGEST_UNIT = 64;
const NODE_HALF = 0.4;
/** Milliseconds from one scene to the next. */
const MOVE = 280;
const ZOOM = [0.5, 8] as const;

/** Scale and shift from units to pixels. */
interface Fit {
  unit: number;
  origin: Place;
}

const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const smooth = (t: number) => t * t * (3 - 2 * t);
const clamp = (v: number, [min, max]: readonly [number, number]) => Math.min(Math.max(v, min), max);

const NOTHING: SceneStep = { note: '', nodes: [], edges: [] };

/** Paints scenes of nodes and edges, and moves them from one scene to the next. */
export class Nodes {
  #scene: SceneStep = NOTHING;
  /** What has to be in the picture. */
  world: World | undefined;
  /** Where nodes and view come from while they move. */
  #before = new Map<number, Place>();
  #fitBefore: Fit | null = null;
  #started: number | null = null;
  #lasting = 0;
  /** As painted last. */
  #fit: Fit | null = null;
  #size: Place = [0, 0];
  #zoom = 1;
  #pan: Place = [0, 0];

  /** `pace` is the time until the next scene comes. No time means no movement. */
  show(scene: SceneStep | null, pace: number, now: number) {
    if (scene === this.#scene) return;
    const t = this.#progress(now);
    this.#before = new Map(this.#scene.nodes.map((n) => [n.id, this.#place(n, t)]));
    this.#fitBefore = this.#fit;
    this.#scene = scene ?? NOTHING;
    this.#lasting = Math.min(MOVE, pace * 0.6);
    // Steps that come in quick succession do not need it, and could not be followed.
    this.#started = this.#lasting > 40 ? now : null;
  }

  #progress(now: number) {
    return this.#started === null ? 1 : smooth(clamp((now - this.#started) / this.#lasting, [0, 1]));
  }

  #place(node: Node, t: number): Place {
    const from = this.#before.get(node.id);
    return from && t < 1 ? [mix(from[0], node.at[0], t), mix(from[1], node.at[1], t)] : node.at;
  }

  #fitted(): Fit | null {
    const world = this.world ?? boundsOf(this.#scene.nodes);
    if (!world) return null;
    const [min, max] = world;
    const [w, h] = this.#size;
    const wide = Math.max(max[0] - min[0], 0.8);
    const tall = Math.max(max[1] - min[1], 0.8);
    const unit = clamp(Math.min((w - 2 * MARGIN) / wide, (h - 2 * MARGIN) / tall), [4, LARGEST_UNIT]) * this.#zoom;
    return { unit, origin: [(w - (min[0] + max[0]) * unit) / 2 + this.#pan[0], (h - (min[1] + max[1]) * unit) / 2 + this.#pan[1]] };
  }

  /** Keeps the place under `at` where it is; without it, the middle. */
  zoom(factor: number, at?: Place) {
    const zoom = clamp(this.#zoom * factor, ZOOM);
    const change = zoom / this.#zoom;
    const from = at ? [at[0] - this.#size[0] / 2, at[1] - this.#size[1] / 2] : [0, 0];
    this.#pan = [from[0] + (this.#pan[0] - from[0]) * change, from[1] + (this.#pan[1] - from[1]) * change];
    this.#zoom = zoom;
    this.#started = null;
  }

  pan(x: number, y: number) {
    this.#pan = [this.#pan[0] + x, this.#pan[1] + y];
    this.#started = null;
  }

  resetView() {
    this.#zoom = 1;
    this.#pan = [0, 0];
  }

  get isViewMoved() {
    return this.#zoom !== 1 || this.#pan[0] !== 0 || this.#pan[1] !== 0;
  }

  /** The place in units under a point of the picture. */
  units([x, y]: Place): Place | null {
    return this.#fit && [(x - this.#fit.origin[0]) / this.#fit.unit, (y - this.#fit.origin[1]) / this.#fit.unit];
  }

  nodeAt(point: Place) {
    const at = this.units(point);
    if (!at || !this.#fit) return null;
    const slack = 6 / this.#fit.unit;
    let nearest: { id: number; distance: number } | null = null;
    for (const node of this.#scene.nodes) {
      const distance = Math.hypot(node.at[0] - at[0], node.at[1] - at[1]);
      if (distance <= node.width / 2 + slack && distance < (nearest?.distance ?? Infinity)) nearest = { id: node.id, distance };
    }
    return nearest?.id ?? null;
  }

  /** Returns whether it still moves and has to be painted again. */
  paint(pen: Pen, p: Palette, now: number) {
    this.#size = [pen.width, pen.height];
    const t = this.#progress(now);
    if (t >= 1) this.#started = null;
    const target = this.#fitted();
    if (!target) return false;
    const from = t < 1 ? this.#fitBefore : null;
    const fit: Fit = from
      ? { unit: mix(from.unit, target.unit, t), origin: [mix(from.origin[0], target.origin[0], t), mix(from.origin[1], target.origin[1], t)] }
      : target;
    this.#fit = fit;
    const onScreen = ([x, y]: Place): Place => [fit.origin[0] + x * fit.unit, fit.origin[1] + y * fit.unit];
    this.#paintEdges(pen, p, t, fit.unit, onScreen);
    for (const node of this.#scene.nodes) {
      pen.context.globalAlpha = this.#before.has(node.id) || this.#started === null ? 1 : t;
      paintNode(pen, node, onScreen(this.#place(node, t)), fit.unit, p);
    }
    pen.context.globalAlpha = 1;
    return this.#started !== null;
  }

  #paintEdges(pen: Pen, p: Palette, t: number, unit: number, onScreen: (at: Place) => Place) {
    const c = pen.context;
    const { nodes, edges } = this.#scene;
    const places = new Map(nodes.map((n) => [n.id, [n, this.#place(n, t)] as const]));
    const arrows = new Set(edges.filter((e) => e.arrow).map((e) => `${e.from} ${e.to}`));
    const labels: [string, Place, string][] = [];
    for (const edge of edges) {
      const [from, to] = [places.get(edge.from), places.get(edge.to)];
      const line = from && to && edgeEnds(edge, from, to, arrows.has(`${edge.to} ${edge.from}`));
      if (!line) continue;
      const isMarked = edge.role !== 'plain';
      const color = isMarked ? roleColor(edge.role, p.dark) : p.muted;
      const [a, b] = [onScreen(line[0]), onScreen(line[1])];
      c.strokeStyle = c.fillStyle = color;
      c.lineWidth = isMarked && edge.role !== 'faint' ? 3 : 1.5;
      c.setLineDash(edge.dashed ? [5, 4] : []);
      if (edge.arrow) paintArrow(c, a, b, clamp(unit * 0.2, [5, 11]));
      else {
        c.beginPath();
        c.moveTo(...a);
        c.lineTo(...b);
        c.stroke();
      }
      if (edge.text) labels.push([edge.text, [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], isMarked ? color : p.text]);
    }
    c.setLineDash([]);
    const small = clamp(unit * 0.27, [10, 13]);
    for (const [text, [x, y], color] of labels) {
      const w = pen.measure(text, small) + 6;
      pen.fill({ x: x - w / 2, y: y - small * 0.68, w, h: small * 1.35 }, p.surface, 3);
      pen.text(text, x, y, small, color);
    }
  }
}

export function boundsOf(nodes: readonly Node[]): World | undefined {
  if (!nodes.length) return undefined;
  const pick = (of: (...values: number[]) => number, side: 1 | -1): Place => [of(...nodes.map((n) => n.at[0] + (side * n.width) / 2)), of(...nodes.map((n) => n.at[1] + side * NODE_HALF))];
  return [pick(Math.min, -1), pick(Math.max, 1)];
}

/** Where an edge begins and ends: at the outlines of its nodes, not in their middle. */
export function edgeEnds(edge: Pick<Edge, 'offset'>, [from, a]: readonly [Node, Place], [to, b]: readonly [Node, Place], hasReturn: boolean): readonly [Place, Place] | null {
  let start: Place = [a[0] + edge.offset, a[1]];
  let end = b;
  const [dx, dy] = [end[0] - start[0], end[1] - start[1]];
  const length = Math.hypot(dx, dy);
  if (length < 1e-3) return null;
  const [x, y] = [dx / length, dy / length];
  if (hasReturn) {
    // Two arrows side by side.
    const [sideX, sideY] = [-y * 0.11, x * 0.11];
    start = [start[0] + sideX, start[1] + sideY];
    end = [end[0] + sideX, end[1] + sideY];
  }
  const reach = (node: Node, offset: number) => {
    if (node.shape === 'circle') return node.width / 2;
    const sideways = Math.abs(x) < 1e-6 ? Infinity : Math.max(node.width / 2 - offset * Math.sign(x), 0) / Math.abs(x);
    const upright = Math.abs(y) < 1e-6 ? Infinity : NODE_HALF / Math.abs(y);
    return Math.min(sideways, upright);
  };
  const [first, last] = [reach(from, edge.offset), reach(to, 0)];
  if (first + last >= length) return null;
  return [[start[0] + x * first, start[1] + y * first], [end[0] - x * last, end[1] - y * last]];
}

/** A line whose end is an arrow head of the given length. */
function paintArrow(c: CanvasRenderingContext2D, from: Place, to: Place, size: number) {
  const [dx, dy] = [to[0] - from[0], to[1] - from[1]];
  const length = Math.hypot(dx, dy);
  if (length < 0.5) return;
  const head = Math.min(size, length);
  const [x, y] = [dx / length, dy / length];
  const base: Place = [to[0] - x * head, to[1] - y * head];
  const [sideX, sideY] = [-y * head * 0.42, x * head * 0.42];
  c.beginPath();
  c.moveTo(...from);
  c.lineTo(...base);
  c.stroke();
  c.beginPath();
  c.moveTo(...to);
  c.lineTo(base[0] + sideX, base[1] + sideY);
  c.lineTo(base[0] - sideX, base[1] - sideY);
  c.fill();
}

function look(node: Node, p: Palette): { ground?: string; border?: string; ink: string } {
  const color = roleColor(node.role, p.dark);
  const looks: Partial<Record<Role, { ground?: string; border?: string; ink: string }>> = {
    plain: node.width < 0.5 ? { ground: p.muted, border: p.surface, ink: p.text } : node.shape === 'cell' ? { ink: p.text } : { ground: p.surface, border: p.muted, ink: p.text },
    faint: { ground: p.surfaceAlt, border: p.borderStrong, ink: p.muted },
    range: { ground: tint(p.surface, color, 0.25), border: color, ink: p.text },
    black: { ground: color, border: p.muted, ink: onRole('black', p.dark) },
  };
  return looks[node.role] ?? { ground: color, border: color, ink: onRole(node.role, p.dark) };
}

function paintNode(pen: Pen, node: Node, [x, y]: Place, unit: number, p: Palette) {
  const [w, h] = [node.width * unit, (node.shape === 'circle' ? node.width : 2 * NODE_HALF) * unit];
  const place = inset({ x: x - w / 2, y: y - h / 2, w, h }, node.shape === 'cell' ? unit * 0.05 : 0);
  const radius = node.shape === 'circle' ? w / 2 : node.shape === 'box' ? Math.min(unit * 0.12, 7) : Math.min(unit * 0.08, 5);
  const { ground, border, ink } = look(node, p);
  if (node.ring) {
    pen.fill(inset(place, -4), roleColor(node.ring, p.dark), radius + 4);
    pen.fill(inset(place, -1.5), p.surface, radius + 1.5);
  }
  if (ground && w > 0) pen.fill(place, ground, radius);
  if (border && w > 3) pen.outline(place, border, 1.5, radius);
  pen.text(node.text, x, y, Math.min(unit * 0.32, 16), ink, 'center', w * (node.shape === 'circle' ? 0.82 : 0.92));
  if (!node.tag) return;
  const small = clamp(unit * 0.27, [10, 13]);
  if (node.shape === 'circle') pen.text(node.tag, place.x + place.w - unit * 0.06, place.y + small * 0.1, small, p.muted, 'left');
  else pen.text(node.tag, x, place.y - small * 0.75, small, p.muted);
}
