#!/usr/bin/env bash
# Publishes the playground to GitHub Pages: builds it (scripts/build-playground.sh) and force-pushes
# the result as the only commit of the orphan branch `gh-pages` (the site plus an empty .nojekyll).
# Pages must serve branch gh-pages, path / (Settings > Pages, or the gh api call in README.md).
# Usage: scripts/deploy-pages.sh [--skip-wasm] [--dir BUILT_DIR] [--remote NAME]
#   --skip-wasm   reuse web/pkg and web/fonts from an earlier scripts/build-web.sh
#   --dir DIR     publish an already built folder instead of building
#   --remote NAME git remote to push to (default origin)
# Live: https://ianwijma.github.io/instant-wireframe/  (all URLs in the page are relative)
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
SKIP=()
DIR=""
REMOTE=origin
while [ $# -gt 0 ]; do
  case $1 in
    --skip-wasm) SKIP=(--skip-wasm) ;;
    --dir) shift; DIR=$(realpath "$1") ;;
    --remote) shift; REMOTE=$1 ;;
    *) echo "unknown option: $1" >&2; exit 1 ;;
  esac
  shift
done

TMP=$(mktemp -d)
cleanup() { git worktree remove --force "$TMP/site" 2>/dev/null || true; rm -rf "$TMP"; }
trap cleanup EXIT

if [ -z "$DIR" ]; then
  DIR=$TMP/dist
  "$ROOT/scripts/build-playground.sh" "${SKIP[@]}" --out "$DIR"
fi
[ -f "$DIR/index.html" ] || { echo "no index.html in $DIR" >&2; exit 1; }

SRC=$(git rev-parse --short HEAD)
git worktree add --detach "$TMP/site" HEAD >/dev/null
cd "$TMP/site"
git checkout -q --orphan gh-pages-deploy
git rm -rfq .
cp -r "$DIR"/. .
: > .nojekyll
git add -A
git -c user.name="${GIT_AUTHOR_NAME:-$(git -C "$ROOT" config user.name)}" -c user.email="${GIT_AUTHOR_EMAIL:-$(git -C "$ROOT" config user.email)}" \
  commit -q -m "Deploy playground from $SRC"
git push --force "$REMOTE" HEAD:gh-pages
echo "pushed gh-pages ($SRC). Live in a minute: https://ianwijma.github.io/instant-wireframe/" >&2
