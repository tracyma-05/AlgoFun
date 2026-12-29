import { call, freshSeed } from '../engine/index.ts';
import type { XiangqiMove, XiangqiThought, XiangqiView } from '../engine/types.ts';
import { Versus } from './versus.ts';

/** Chinese chess. Red has the even moves. */
export class XiangqiGame extends Versus<XiangqiMove, XiangqiView, XiangqiThought> {
  /** The piece that moves next. */
  chosen: number | null = null;

  constructor(level: number) {
    super(level, call('xiangqi', { moves: [] }));
  }

  protected look(moves: readonly XiangqiMove[]) {
    return call('xiangqi', { moves });
  }

  protected think(moves: readonly XiangqiMove[]) {
    return this.background.ask('xiangqiThink', { moves, level: this.level, seed: freshSeed() });
  }

  get isOver() {
    return this.view.outcome !== null;
  }

  /** The player's side. */
  get me() {
    return this.isSecond ? 1 : 0;
  }

  /** Where the chosen piece can go. */
  get targets() {
    return this.view.legal.filter(([from]) => from === this.chosen).map(([, to]) => to);
  }

  /** Chooses an own piece, or moves the chosen one. */
  press(at: number) {
    if (!this.isMyTurn || this.isOver) return;
    if (this.view.pieces[at]?.[1] === this.me) {
      this.chosen = this.chosen === at ? null : at;
      this.changed();
    } else if (this.chosen !== null && this.targets.includes(at)) this.play([this.chosen, at]);
  }

  protected override show(moves: readonly XiangqiMove[], thought: XiangqiThought | null = null) {
    this.chosen = null;
    super.show(moves, thought);
  }
}
