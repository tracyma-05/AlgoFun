// Compiles crates/algo-web for the browser into src/engine/algo.wasm.
import { spawnSync } from 'node:child_process';
import { copyFileSync, readFileSync, statSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';

const root = fileURLToPath(new URL('../../', import.meta.url));
const target = 'wasm32-unknown-unknown';
// The file is public, and the messages of a panic would name the folders of whoever built it.
const flags = [`--remap-path-prefix=${homedir()}=~`, `--remap-path-prefix=${process.env.CARGO_HOME ?? join(homedir(), '.cargo')}=cargo`];
const built = spawnSync('cargo', ['build', '-p', 'algo-web', '--profile', 'web', '--target', target, '--target-dir', 'target', ...process.argv.slice(2)], {
  cwd: root,
  stdio: 'inherit',
  env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join('\x1f') },
});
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
