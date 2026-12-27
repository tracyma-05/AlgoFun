#!/usr/bin/env bash
# Builds a release of the web page for install.sh into <out-dir>. Used by the Jenkinsfile; also runs by hand on Linux.
#
#   deploy/build.sh <out-dir>
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:?usage: build.sh <out-dir>}"
rm -rf "$OUT" && mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"

echo "==> Compiling the algorithms"
bash "$ROOT/deploy/workspace.sh"
cd "$ROOT/web"
npm ci --prefer-offline --no-audit --no-fund
npm run wasm -- --locked --manifest-path target/web-workspace/Cargo.toml

echo "==> Building the page"
VITE_BASE=/algofun/ npm run build:page
cp -r dist "$OUT/algofun"

cp "$ROOT/deploy/install.sh" "$ROOT/deploy/nginx-algofun.conf" "$OUT/"
