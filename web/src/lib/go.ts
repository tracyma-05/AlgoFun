import { call, freshSeed } from '../engine/index.ts';
import type { GoCount, GoMove, GoThought, GoView } from '../engine/types.ts';
import { Versus } from './versus.ts';

/** Go. Black has the even moves. */
export class GoGame extends Versus<GoMove, GoView, GoThought> {
  side: number;
  /** Only after the end. */
  count: GoCount | null = null;

  constructor(level: number, side: number) {
    super(level, call('go', { side, moves: [] }));
    this.side = side;
  }

  protected look(moves: readonly GoMove[]) {
    return call('go', { side: this.side, moves });
  }

  protected think(moves: readonly GoMove[]) {
    return this.background.ask('goThink', { side: this.side, moves, level: this.level, seed: freshSeed() });
  }

  protected override async finish() {
    this.count = await this.background.ask('goJudge', { side: this.side, moves: this.moves });
    this.isBusy = false;
    this.changed();
  }

  get isOver() {
    return this.view.over;
  }

  setSide(side: number) {
    this.side = side;
    this.start();
  }

  protected override show(moves: readonly GoMove[], thought: GoThought | null = null) {
    this.count = null;
    super.show(moves, thought);
  }
}
