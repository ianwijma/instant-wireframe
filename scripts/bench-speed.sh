#!/usr/bin/env bash
# Speed benchmark. Writes docs/speed.json (+ docs/speed-env.json). docs/speed.md is
# hand-written from those numbers. Needs web/ built (scripts/build-web.sh) and
# target/release/wf. Builds the two embedded-font variants into target/bench-builds/.
# The static server and Chromium live inside scripts/bench/bench.mjs and are closed there.
# Env: REPEATS=<n> (default 9).
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
export LOG_DIR=$ROOT/target/bench-builds/logs

cargo build --release -p wf-cli >/dev/null 2>&1
"$ROOT/scripts/build-web.sh"
"$ROOT/scripts/build-web.sh" --one all-styles,png,font-sans "$ROOT/target/bench-builds/sans"
"$ROOT/scripts/build-web.sh" --one all-styles,png,font-patrick-hand "$ROOT/target/bench-builds/patrick-hand"
node "$ROOT/scripts/bench/bench.mjs"
