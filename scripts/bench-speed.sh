#!/usr/bin/env bash
# Speed benchmark. Writes docs/speed.json (+ docs/speed-env.json). docs/speed.md is
# hand-written from those numbers. Needs web/ built (scripts/build-web.sh) and
# target/release/wf. Browser fonts are fetched on demand, never embedded.
# The static server and Chromium live inside scripts/bench/bench.mjs and are closed there.
# Env: REPEATS=<n> (default 9).
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
cargo build --release -p wf-cli >/dev/null 2>&1
"$ROOT/scripts/build-web.sh"
node "$ROOT/scripts/bench/bench.mjs"
