#!/usr/bin/env bash
# Builds the browser packages into web/ (build output, git-ignored):
#   web/pkg/svg/   features all-styles            (no png)
#   web/pkg/png/   features all-styles,png        (no embedded fonts)
#   web/fonts/     crates/wf-core/fonts/*.ttf
# Usage: scripts/build-web.sh
# Extra builds (used by bench-speed.sh): scripts/build-web.sh --one <features> <outdir>
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
TARGET_WASM=target/wasm32-unknown-unknown/wasm/wf_wasm.wasm
OPT_FLAGS=(-Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-multivalue --enable-reference-types)

# logged <logfile> <command...>: output goes to the log. On failure the log is shown on stderr (the last 40 lines, all of it
# when CI is set) so a failed run says why.
logged() {
  local logfile=$1
  shift
  if ! "$@" >"$logfile" 2>&1; then
    echo "build-web: '$1' failed, log: $logfile" >&2
    if [ -n "${CI:-}" ]; then cat "$logfile" >&2; else tail -n 40 "$logfile" >&2; fi
    exit 1
  fi
}

build_one() { # features outdir
  local feats=$1 out=$2 log
  log=${LOG_DIR:-$ROOT/target/build-web}
  mkdir -p "$log"
  echo ">> $out  [$feats]" >&2
  logged "$log/cargo.log" cargo build --target wasm32-unknown-unknown --profile wasm -p wf-wasm --no-default-features --features "$feats"
  rm -rf "$out"
  logged "$log/bindgen.log" wasm-bindgen --target web --no-typescript --out-dir "$out" "$TARGET_WASM"
  wasm-opt "${OPT_FLAGS[@]}" "$out/wf_wasm_bg.wasm" -o "$out/wf_wasm_bg.opt.wasm"
  mv "$out/wf_wasm_bg.opt.wasm" "$out/wf_wasm_bg.wasm"
}

if [ "${1:-}" = "--one" ]; then
  build_one "$2" "$3"
  exit 0
fi

build_one all-styles "$ROOT/web/pkg/svg"
build_one all-styles,png "$ROOT/web/pkg/png"

rm -rf "$ROOT/web/fonts"
mkdir -p "$ROOT/web/fonts"
cp "$ROOT"/crates/wf-core/fonts/*.ttf "$ROOT/web/fonts/"
echo "web/ ready:" >&2
ls -l "$ROOT/web/pkg/svg/wf_wasm_bg.wasm" "$ROOT/web/pkg/png/wf_wasm_bg.wasm" >&2
