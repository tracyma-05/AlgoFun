import { Background, Stopped } from '../engine/background.ts';
import { attempt } from './hooks.ts';
import { Store } from './store.ts';

/** A game against the computer, which thinks in a worker. The first player has the even moves. */
export abstract class Versus<Move, View, Thought extends { at: Move }> extends Store {
  protected readonly background = new Background();
  moves: readonly Move[] = [];
  view: View;
  /** The computer makes the first move. */
  isSecond = false;
  /** Holds from the next move of the computer on. */
  level: number;
  isBusy = false;
  /** Behind the last move of the computer. */
  thought: Thought | null = null;
  problem: string | null = null;

  constructor(level: number, view: View) {
    super();
    this.level = level;
    this.view = view;
  }

  /** What the moves lead to. Throws a refusal if one of them is not allowed. */
  protected abstract look(moves: readonly Move[]): View;
  protected abstract think(moves: readonly Move[]): Promise<Thought>;
  abstract get isOver(): boolean;
  /** Something may remain to be done after the last move. */
  protected finish(): Promise<void> | null {
    return null;
  }

  get isMyTurn() {
    return this.moves.length % 2 === (this.isSecond ? 1 : 0);
  }

  get canUndo() {
    return this.moves.length > (this.isSecond ? 1 : 0);
  }

  start(isSecond = this.isSecond) {
    this.isSecond = isSecond;
    this.show([]);
  }

  setLevel(level: number) {
    this.level = level;
    this.changed();
  }

  play(move: Move) {
    if (!this.isMyTurn || this.isOver) return;
    const problem = attempt(() => this.show([...this.moves, move]));
    if (problem === null) return;
    this.problem = problem;
    this.changed();
  }

  /** Back to before the player's last move. */
  undo() {
    if (this.canUndo) this.show(this.moves.slice(0, this.isMyTurn ? -2 : -1));
  }

  /** Has to be called when the page goes away. */
  dispose() {
    this.background.dispose();
    this.isBusy = false;
  }

  /** An older search is no longer of use, and the computer may have to move. */
  protected show(moves: readonly Move[], thought: Thought | null = null) {
    this.view = this.look(moves);
    this.background.stop();
    this.moves = moves;
    this.thought = thought;
    this.problem = null;
    const work = this.isOver ? this.finish() : this.isMyTurn ? null : this.#answer();
    this.isBusy = work !== null;
    this.changed();
    work?.catch((error: unknown) => {
      if (error instanceof Stopped) return;
      this.isBusy = false;
      this.problem = error instanceof Error ? error.message : String(error);
      this.changed();
    });
  }

  async #answer() {
    const thought = await this.think(this.moves);
    this.show([...this.moves, thought.at], thought);
  }
}
