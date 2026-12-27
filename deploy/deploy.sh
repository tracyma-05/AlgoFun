#!/usr/bin/env bash
# Builds and tests the web page on this computer and installs it on the web server over SSH.
# The server needs nginx, curl and sudo without a password. It needs neither Rust nor Node.
#
#   deploy/deploy.sh <user@server>
#
# In PowerShell: & 'C:\Program Files\Git\bin\bash.exe' deploy/deploy.sh <user@server>
set -euo pipefail

SERVER="${1:?usage: deploy.sh <user@server>}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
RELEASE="$ROOT/artifacts/web-release"
URL=https://www.lemontree.asia/algofun/

for tool in cargo node npm; do
  command -v "$tool" >/dev/null && continue
  echo "$tool not found. On Windows, run this with Git Bash; plain 'bash' in PowerShell is the one of WSL." >&2
  exit 1
done
remote() { ssh -o BatchMode=yes -o ConnectTimeout=10 "$SERVER" "$@"; }

echo "==> Checking the server"
remote 'command -v curl >/dev/null && sudo -n test -d /etc/nginx/applications.d' || {
  echo "$SERVER does not answer, or lacks curl, sudo without a password or /etc/nginx/applications.d" >&2
  exit 1
}

# Without its client in Next.SSO nobody could sign in. The challenge is the example of RFC 7636.
SIGN_IN="https://www.lemontree.asia/sso/identity/connect/authorize?client_id=algofun_web&response_type=code&scope=openid%20profile%20offline_access&redirect_uri=https%3A%2F%2Fwww.lemontree.asia%2Falgofun%2Fsignin-callback&code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM&code_challenge_method=S256"
answer="$(curl -s -o /dev/null -m 20 -w '%{http_code}' "$SIGN_IN" || true)"
[ "$answer" = 302 ] || {
  echo "Next.SSO does not know the client algofun_web yet (it answered $answer, not 302): docs/PLAN.md" >&2
  exit 1
}

bash "$ROOT/deploy/build.sh" "$RELEASE"

echo "==> Testing"
cd "$ROOT"
cargo test --quiet --locked --manifest-path target/web-workspace/Cargo.toml --target-dir target
npm --prefix web test

echo "==> Installing $(git describe --always --dirty) on $SERVER"
# The output of install.sh goes to a file: writing to a broken connection would end it halfway.
tar -C "$RELEASE" -czf - . | remote '
  set -eu
  dir=$(mktemp -d /tmp/algofun-web.XXXXXX)
  trap "rm -rf \"$dir\"" EXIT
  tar -C "$dir" -xzf -
  code=0
  bash "$dir/install.sh" "$dir" > "$dir/log" 2>&1 < /dev/null || code=$?
  cat "$dir/log"
  exit "$code"'

echo "==> Opening $URL"
curl -sSf -o /dev/null -m 20 "$URL" || {
  echo "installed, but the address does not answer from here" >&2
  exit 1
}
echo "==> Done: $URL"
