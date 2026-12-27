#!/usr/bin/env bash
# Builds a release of the web page for install.sh into <out-dir>. Used by deploy.sh and the Jenkinsfile.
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
# Git Bash would hand it to Node as C:/Program Files/Git/algofun/.
export MSYS2_ENV_CONV_EXCL=VITE_BASE
VITE_BASE=/algofun/ npm run build:page
cp -r dist "$OUT/algofun"

cp "$ROOT/deploy/install.sh" "$ROOT/deploy/nginx-algofun.conf" "$OUT/"
