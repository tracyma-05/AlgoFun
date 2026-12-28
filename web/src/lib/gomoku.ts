import { Background, Stopped } from '../engine/background.ts';
import { call, freshSeed } from '../engine/index.ts';
import type { GomokuThought, GomokuView } from '../engine/types.ts';
import { Store } from './store.ts';

const NOTHING: GomokuView = { line: [], over: false };

/** Five in a row against the computer, which thinks in a worker. Black has the even moves. */
export class GomokuGame extends Store {
  readonly #background = new Background();
  moves: readonly number[] = [];
  view = NOTHING;
  /** The player has the white stones. */
  isSecond = false;
  /** Holds from the next move of the computer on. */
  level = 2;
  isThinking = false;
  /** Behind the last move of the computer. */
  thought: GomokuThought | null = null;
  problem: string | null = null;

  get isMyTurn() {
    return this.moves.length % 2 === (this.isSecond ? 1 : 0);
  }

  get canUndo() {
    return this.moves.length > (this.isSecond ? 1 : 0);
  }

  start(isSecond = this.isSecond) {
    this.isSecond = isSecond;
    this.#show([]);
  }

  setLevel(level: number) {
    this.level = level;
    this.changed();
  }

  play(at: number) {
    if (this.isMyTurn && !this.view.over && !this.moves.includes(at)) this.#show([...this.moves, at]);
  }

  /** Back to before the player's last move. */
  undo() {
    if (this.canUndo) this.#show(this.moves.slice(0, this.isMyTurn ? -2 : -1));
  }

  /** Has to be called when the page goes away. */
  dispose() {
    this.#background.dispose();
    this.isThinking = false;
  }

  /** An older search is no longer of use, and the computer may have to move. */
  #show(moves: readonly number[]) {
    this.#background.stop();
    this.moves = moves;
    this.view = call('gomoku', { moves });
    this.thought = this.problem = null;
    this.isThinking = !this.isMyTurn && !this.view.over;
    this.changed();
    if (this.isThinking) this.#think();
  }

  #think() {
    this.#background.run({ think: { moves: this.moves, level: this.level, seed: freshSeed() } }).then(
      (result) => {
        this.isThinking = false;
        if ('thought' in result) {
          this.moves = [...this.moves, result.thought.at];
          this.view = call('gomoku', { moves: this.moves });
          this.thought = result.thought;
        } else if ('error' in result) this.problem = result.error;
        this.changed();
      },
      (error: unknown) => {
        if (error instanceof Stopped) return;
        this.isThinking = false;
        this.problem = String(error);
        this.changed();
      },
    );
  }
}
