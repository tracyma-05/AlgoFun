/// <reference lib="webworker" />
import { Engine } from './engine.ts';
import type { CallName, Calls, Shot } from './types.ts';

export type Work = { shot: Shot } | { solve: Calls['calendarSolve'][0] } | { [K in CallName]: { call: K; input: Calls[K][0] } }[CallName];
export interface Drawn {
  image: ImageBitmap;
  fit: number;
}
export type Result = { drawn: Drawn } | { solutions: Calls['calendarSolve'][1] } | { answer: unknown } | { error: string };

declare const self: DedicatedWorkerGlobalScope;

let engine: Promise<Engine> | undefined;

async function work(input: Work): Promise<Result> {
  if (!engine) throw new Error('The engine has not started');
  const ready = await engine;
  if ('solve' in input) return { solutions: ready.call('calendarSolve', input.solve) };
  if ('call' in input) return { answer: ready.call(input.call, input.input) };
  const [width, height, fit] = ready.call('fractal', input.shot);
  return { drawn: { image: await createImageBitmap(new ImageData(ready.pixels(width, height), width, height)), fit } };
}

self.onmessage = async ({ data }: MessageEvent<WebAssembly.Module | Work>) => {
  if (data instanceof WebAssembly.Module) {
    engine = Engine.start(data);
    return;
  }
  const result = await work(data).catch((error: unknown): Result => ({ error: error instanceof Error ? error.message : String(error) }));
  self.postMessage(result, 'drawn' in result ? [result.drawn.image] : []);
};
