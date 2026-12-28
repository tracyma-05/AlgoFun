/// <reference lib="webworker" />
import { Engine } from './engine.ts';
import type { Calls, GomokuThought, Shot } from './types.ts';

export type Work = { shot: Shot } | { solve: Calls['calendarSolve'][0] } | { think: Calls['gomokuThink'][0] };
export interface Drawn {
  image: ImageBitmap;
  fit: number;
}
export type Result = { drawn: Drawn } | { solutions: Calls['calendarSolve'][1] } | { thought: GomokuThought } | { error: string };

declare const self: DedicatedWorkerGlobalScope;

let engine: Promise<Engine> | undefined;

async function work(input: Work): Promise<Result> {
  if (!engine) throw new Error('The engine has not started');
  const ready = await engine;
  if ('solve' in input) return { solutions: ready.call('calendarSolve', input.solve) };
  if ('think' in input) return { thought: ready.call('gomokuThink', input.think) };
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
