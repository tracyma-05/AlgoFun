import { compiledModule } from './index.ts';
import type { CallName, Calls } from './types.ts';
import type { Result, Work } from './worker.ts';

/** The work was given up before it was done. */
export class Stopped extends Error {}

/**
 * One piece of work at a time, away from the page. Work cannot be interrupted from outside, so stopping it ends the
 * worker; the next one starts quickly, because the module is compiled already.
 */
export class Background {
  #worker: Worker | null = null;
  #giveUp: (() => void) | null = null;

  /** Gives up what was being worked on before. */
  run(work: Work): Promise<Result> {
    this.stop();
    const worker = (this.#worker ??= start());
    return new Promise<Result>((resolve, reject) => {
      this.#giveUp = () => reject(new Stopped());
      worker.onmessage = ({ data }: MessageEvent<Result>) => {
        this.#giveUp = null;
        resolve(data);
      };
      worker.onerror = (event) => {
        this.#giveUp = null;
        this.dispose();
        reject(new Error(event.message));
      };
      worker.postMessage(work);
    });
  }

  /** A call that takes too long for the page. */
  async ask<K extends CallName>(call: K, input: Calls[K][0]): Promise<Calls[K][1]> {
    const result = await this.run({ call, input } as Work);
    if ('answer' in result) return result.answer as Calls[K][1];
    throw new Error('error' in result ? result.error : 'There was no answer');
  }

  stop() {
    if (this.#giveUp) this.dispose();
  }

  /** Has to be called when the page goes away. A later `run` starts again. */
  dispose() {
    this.#worker?.terminate();
    this.#worker = null;
    this.#giveUp?.();
    this.#giveUp = null;
  }
}

function start() {
  const worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });
  worker.postMessage(compiledModule());
  return worker;
}
