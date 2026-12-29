import { call, freshSeed } from '../engine/index.ts';
import type { GomokuThought, GomokuView } from '../engine/types.ts';
import { Versus } from './versus.ts';

/** Five in a row. Black has the even moves. */
export class GomokuGame extends Versus<number, GomokuView, GomokuThought> {
  constructor(level: number) {
    super(level, { line: [], over: false });
  }

  protected look(moves: readonly number[]) {
    return call('gomoku', { moves });
  }

  protected think(moves: readonly number[]) {
    return this.background.ask('gomokuThink', { moves, level: this.level, seed: freshSeed() });
  }

  get isOver() {
    return this.view.over;
  }

  override play(at: number) {
    if (!this.moves.includes(at)) super.play(at);
  }
}
