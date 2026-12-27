import { Engine } from './engine.ts';
import type { Calls, CallName } from './types.ts';
import address from './algo.wasm?url';

let module: WebAssembly.Module | undefined;
let engine: Engine | undefined;

async function compile() {
  const response = await fetch(address);
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  // Compiling while it loads needs the right content type, which not every server sends.
  if (response.headers.get('content-type')?.startsWith('application/wasm')) return WebAssembly.compileStreaming(response);
  return WebAssembly.compile(await response.arrayBuffer());
}

export async function startEngine() {
  module ??= await compile();
  engine ??= await Engine.start(module);
}

const notStarted = () => new Error('The engine has not started');

/** Only after `startEngine`, which the page waits for before it shows anything. */
export function call<K extends CallName>(name: K, input: Calls[K][0]): Calls[K][1] {
  if (!engine) throw notStarted();
  return engine.call(name, input);
}

/** For the workers, which then need not compile it again. */
export function compiledModule() {
  if (!module) throw notStarted();
  return module;
}

export const close = (handle: number) => void call('close', { handle });

export const freshSeed = () => Math.floor(Math.random() * 2 ** 32);
