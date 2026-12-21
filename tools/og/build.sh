#!/usr/bin/env bash
# Render the per-article OG images into <root>/static/og before `zola build`.
# Docker only (official images), no host installs. Output is not committed (.gitignore: static/og/).
#
# Usage: tools/og/build.sh --root <site root> [--cache <dir>]
#   --root   site checkout or exported tree (contains config.toml, content/, design/og-template.svg)
#   --cache  persistent cache for converted fonts and rendered PNGs (default <root>/.og-cache);
#            unchanged inputs are never rendered twice
#
# Steps:
#   1. static/fonts/*.woff2 -> merged TTF (python:3.12.8-slim + fonttools 4.55.3), cached by input hash
#   2. build tools/og (rust:1.100.1-slim, --locked, cargo cache volume kuzop-cargo)
#   3. render: <root>/static/og/{th,en}/<slug>-<hash12>.png + manifest.json
set -euo pipefail

root="" cache=""
while [ $# -gt 0 ]; do
  case "$1" in
    --root) root=$2; shift ;;
    --cache) cache=$2; shift ;;
    -h | --help) sed -n 2,15p "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done
[ -n "$root" ] || { echo "--root is required" >&2; exit 2; }
root=$(cd "$root" && pwd)
cache=${cache:-$root/.og-cache}
mkdir -p "$cache"
cache=$(cd "$cache" && pwd)
uid="$(id -u):$(id -g)"
RUST_IMAGE=rust:1.100.1-slim
PY_IMAGE=python:3.12.8-slim
CARGO_VOLUME=kuzop-cargo

# 1. fonts
font_key=$(cat "$root"/static/fonts/ibm-plex-sans-thai-*-normal.woff2 "$root/tools/og/fonts.py" | sha256sum | cut -c1-16)
fonts="$cache/fonts-$font_key"
if [ ! -f "$fonts/plex-thai-600.ttf" ]; then
  echo "og: converting fonts ($font_key)"
  mkdir -p "$fonts"
  docker run --rm -u "$uid" -e HOME=/tmp -e PIP_DISABLE_PIP_VERSION_CHECK=1 \
    -v "$root":/site:ro -v "$fonts":/out "$PY_IMAGE" sh -c \
    'pip install -q --user fonttools==4.55.3 brotli==1.1.0 && python /site/tools/og/fonts.py /site/static/fonts /out'
fi

# 2. build
if ! docker volume inspect "$CARGO_VOLUME" >/dev/null 2>&1; then
  docker volume create "$CARGO_VOLUME" >/dev/null
  docker run --rm -v "$CARGO_VOLUME":/cargo "$RUST_IMAGE" chown "$uid" /cargo
fi
docker run --rm -u "$uid" -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR=/cargo/target-og \
  -v "$CARGO_VOLUME":/cargo -v "$root/tools/og":/w -w /w "$RUST_IMAGE" cargo build --release --locked -q

# 3. render
mkdir -p "$cache/png"
docker run --rm -u "$uid" -v "$CARGO_VOLUME":/cargo:ro -v "$root":/site -v "$fonts":/fonts:ro \
  -v "$cache/png":/cache -w /site "$RUST_IMAGE" \
  /cargo/target-og/release/kuzop-og --fonts /fonts --cache /cache
