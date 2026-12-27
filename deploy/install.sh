#!/usr/bin/env bash
# Installs a built release of the web page. Runs ON the web server; privileged steps go through sudo.
# Whatever goes wrong, the previous release and its nginx configuration come back.
#
#   install.sh <release-dir>
#
# <release-dir> must contain: algofun/ (the built page) and nginx-algofun.conf.
set -euo pipefail

SRC="$(cd "${1:?usage: install.sh <release-dir>}" && pwd)"
SITE=www.lemontree.asia
WEB=/opt/algofun-web
CONF=/etc/nginx/applications.d/algofun.conf

for file in algofun/index.html algofun/sw.js algofun/manifest.webmanifest nginx-algofun.conf; do
  [ -f "$SRC/$file" ] || { echo "missing in the release: $file" >&2; exit 1; }
done
WASM="$(cd "$SRC/algofun" && ls assets/*.wasm)"

page_changed=0
conf_changed=0
finish() {
  local code=$?
  [ "$code" = 0 ] && return
  sudo -n rm -rf "$WEB.new"
  if [ "$page_changed" = 1 ]; then
    echo "going back to the previous release" >&2
    sudo -n rm -rf "$WEB"
    if [ -d "$WEB.prev" ]; then sudo -n mv "$WEB.prev" "$WEB"; fi
  fi
  if [ "$conf_changed" = 1 ]; then
    if [ -f "$CONF.prev" ]; then sudo -n mv "$CONF.prev" "$CONF"; else sudo -n rm -f "$CONF"; fi
    if sudo -n nginx -t 2>/dev/null; then sudo -n systemctl reload nginx; fi
  fi
  exit "$code"
}
trap finish EXIT

sudo -n rm -rf "$WEB.new"
sudo -n mkdir -p "$WEB.new"
sudo -n cp -r "$SRC/algofun" "$WEB.new/"
sudo -n chown -R root:root "$WEB.new"
sudo -n chmod -R u=rwX,go=rX "$WEB.new"

sudo -n rm -rf "$WEB.prev"
if [ -d "$WEB" ]; then sudo -n mv "$WEB" "$WEB.prev"; fi
page_changed=1
sudo -n mv "$WEB.new" "$WEB"

if ! sudo -n cmp -s "$SRC/nginx-algofun.conf" "$CONF"; then
  sudo -n rm -f "$CONF.prev"
  if [ -f "$CONF" ]; then sudo -n cp "$CONF" "$CONF.prev"; fi
  conf_changed=1
  sudo -n install -m 644 "$SRC/nginx-algofun.conf" "$CONF"
  sudo -n nginx -t
  sudo -n systemctl reload nginx
  sleep 1
fi

# Through the nginx of this machine, not through what is in front of it.
get() { curl -s -m 20 --resolve "$SITE:443:127.0.0.1" "$@"; }
failed=0
expect() {  # expect <path> <status> [content type]
  local got
  got="$(get -o /dev/null -w '%{http_code} %{content_type}' "https://$SITE$1" || true)"
  printf '   %-40s %s\n' "$1" "$got"
  case "$got" in
    "$2 ${3:-}"*) ;;
    *) echo "   ^ expected $2 ${3:-}" >&2; failed=1 ;;
  esac
}
expect /algofun 301
expect /algofun/ 200 text/html
expect /algofun/sort/quick 200 text/html
expect /algofun/sw.js 200
expect /algofun/manifest.webmanifest 200 application/manifest+json
expect "/algofun/$WASM" 200 application/wasm
expect /algofun/assets/missing.js 404
# What the page itself asks for: the files can be in place while it looks for them at another address.
while read -r path; do
  expect "$path" 200
done < <(grep -oE '(src|href)="[^"]+"' "$SRC/algofun/index.html" | cut -d'"' -f2)
if ! get "https://$SITE/algofun/" | cmp -s - "$SRC/algofun/index.html"; then
  echo "   the page is not the one of this release" >&2
  failed=1
fi
exit "$failed"
