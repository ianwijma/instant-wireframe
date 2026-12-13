#!/usr/bin/env bash
# Builds the playground into dist/playground/ (git-ignored): a self-contained
# static folder that works from any static host and from a sub-path.
#   dist/playground/index.html, playground.css, *.js   web/playground/
#   dist/playground/wf/wf-loader.js, pkg/svg, pkg/png, fonts/   the real WASM build
# Usage: scripts/build-playground.sh [--skip-wasm] [--out DIR]
#   --skip-wasm  reuse web/pkg and web/fonts from an earlier scripts/build-web.sh
#   --out DIR    assemble somewhere else (default dist/playground)
# Open it: python3 -m http.server -d dist/playground 8080   (any static server; file:// will not load WASM)
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
OUT=$ROOT/dist/playground
SKIP=0
while [ $# -gt 0 ]; do
  case $1 in
    --skip-wasm) SKIP=1 ;;
    --out) shift; OUT=$(realpath -m "$1") ;;
    *) echo "unknown option: $1" >&2; exit 1 ;;
  esac
  shift
done

if [ "$SKIP" = 0 ]; then
  CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4} "$ROOT/scripts/build-web.sh"
fi
for f in web/pkg/svg/wf_wasm_bg.wasm web/pkg/png/wf_wasm_bg.wasm web/fonts; do
  [ -e "$f" ] || { echo "missing $f: run without --skip-wasm" >&2; exit 1; }
done

rm -rf "$OUT"
mkdir -p "$OUT/wf"
cp "$ROOT"/web/playground/* "$OUT/"
cp "$ROOT/assets/icon.svg" "$OUT/icon.svg"
cp "$ROOT/web/wf-loader.js" "$OUT/wf/"
cp -r "$ROOT/web/pkg" "$OUT/wf/"
# only the fonts the loader can ask for (FILES in wf-loader.js)
mkdir -p "$OUT/wf/fonts"
for f in LiberationSans-Regular LiberationSans-Bold ShareTechMono-Regular PatrickHand-Regular; do
  cp "$ROOT/web/fonts/$f.ttf" "$OUT/wf/fonts/"
done

echo "playground ready: $OUT" >&2
echo "gzip sizes (bytes):" >&2
gz() { printf '  %-28s %8d\n' "$1" "$(gzip -9 -c "$2" | wc -c)"; }
gz "page (html+css+js)" <(cat "$OUT"/index.html "$OUT"/*.css "$OUT"/*.js "$OUT"/wf/wf-loader.js)
gz "svg build (wasm)" "$OUT/wf/pkg/svg/wf_wasm_bg.wasm"
gz "svg build (js)" "$OUT/wf/pkg/svg/wf_wasm.js"
gz "png build (wasm)" "$OUT/wf/pkg/png/wf_wasm_bg.wasm"
gz "png build (js)" "$OUT/wf/pkg/png/wf_wasm.js"
for f in "$OUT"/wf/fonts/*.ttf; do gz "font $(basename "$f")" "$f"; done
echo "serve: python3 -m http.server -d \"$OUT\" 8080" >&2
