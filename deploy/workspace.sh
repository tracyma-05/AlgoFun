#!/usr/bin/env bash
# Copies the workspace without the desktop app to target/web-workspace.
# The desktop app needs the private repository Next.Theme, and cargo asks for it even when it builds something else.
#
#   deploy/workspace.sh
#   cargo test --locked --manifest-path target/web-workspace/Cargo.toml --target-dir target
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
COPY="$ROOT/target/web-workspace"
rm -rf "$COPY" && mkdir -p "$COPY"
# -p: cargo compiles again what has a new date.
cp -Rp "$ROOT/crates" "$ROOT/Cargo.toml" "$ROOT/Cargo.lock" "$ROOT/rust-toolchain.toml" "$COPY/"
sed -i -e 's#^members = .*#members = ["crates/*"]#' -e '/^default-members = /d' "$COPY/Cargo.toml"
# Takes the packages of the desktop app out of the lock file. After that no cargo command changes it, so several can run
# side by side with --locked.
cargo fetch --quiet --manifest-path "$COPY/Cargo.toml"
