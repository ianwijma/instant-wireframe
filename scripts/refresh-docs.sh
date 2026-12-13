#!/usr/bin/env bash
# Rebuilds everything the README shows: web build, size matrix, speed bench, charts.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release -p wf-cli
scripts/build-web.sh
scripts/size-matrix.sh
scripts/bench-speed.sh
node scripts/charts.mjs
node scripts/readme-table.mjs   # rewrites only the generated block in README.md
