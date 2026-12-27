// Compiles crates/algo-web for the browser into src/engine/algo.wasm.
import { spawnSync } from 'node:child_process';
import { copyFileSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';
import { readFileSync } from 'node:fs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const target = 'wasm32-unknown-unknown';
const built = spawnSync('cargo', ['build', '-p', 'algo-web', '--profile', 'web', '--target', target, ...process.argv.slice(2)], { cwd: root, stdio: 'inherit' });
if (built.error) throw built.error;
if (built.status !== 0) {
  console.error(`\nIf the target is missing: rustup target add ${target}`);
  process.exit(built.status ?? 1);
}
const from = `${root}target/${target}/web/algo_web.wasm`;
const to = fileURLToPath(new URL('../src/engine/algo.wasm', import.meta.url));
copyFileSync(from, to);
const kb = (bytes) => `${Math.round(bytes / 1024)} KB`;
console.log(`src/engine/algo.wasm: ${kb(statSync(to).size)}, ${kb(gzipSync(readFileSync(to)).length)} compressed`);
