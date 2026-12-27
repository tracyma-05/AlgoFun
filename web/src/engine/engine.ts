import type { Calls, CallName } from './types.ts';

interface Exports {
  memory: WebAssembly.Memory;
  algo_request(length: number): number;
  algo_call(): number;
  algo_answer(): number;
  algo_pixels(): number;
}

/** The algorithm refused what it was given, with a reason for the user. */
export class Refusal extends Error {}

/** The algorithms: crates/algo-web, compiled to WebAssembly. */
export class Engine {
  readonly #exports: Exports;
  readonly #encoder = new TextEncoder();
  readonly #decoder = new TextDecoder();

  constructor(instance: WebAssembly.Instance) {
    this.#exports = instance.exports as unknown as Exports;
  }

  static async start(module: WebAssembly.Module) {
    return new Engine(await WebAssembly.instantiate(module));
  }

  call<K extends CallName>(name: K, input: Calls[K][0]): Calls[K][1] {
    const { memory, algo_request, algo_call, algo_answer } = this.#exports;
    const request = this.#encoder.encode(JSON.stringify({ call: name, ...input }));
    const at = algo_request(request.length);
    // A call can make the memory grow, which replaces its buffer: it is looked up anew each time.
    new Uint8Array(memory.buffer).set(request, at);
    const length = algo_call();
    const answer = JSON.parse(this.#decoder.decode(new Uint8Array(memory.buffer, algo_answer(), length))) as { ok: Calls[K][1] } | { error: string };
    if ('error' in answer) throw new Refusal(answer.error);
    return answer.ok;
  }

  /** A copy of the picture of the last `fractal`. */
  pixels(width: number, height: number) {
    return new Uint8ClampedArray(this.#exports.memory.buffer, this.#exports.algo_pixels(), width * height * 4).slice();
  }

  get memory() {
    return this.#exports.memory.buffer.byteLength;
  }
}
