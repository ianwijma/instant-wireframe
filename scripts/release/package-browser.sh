#!/usr/bin/env bash
# Release workflow, `browser` job: builds the two WASM packages with scripts/build-web.sh and writes
# dist/wf-browser-<VERSION>.tar.gz. Needs the wasm32-unknown-unknown target, wasm-bindgen-cli (same version as Cargo.lock)
# and wasm-opt (binaryen).
#
# Contents (the layout web/wf-loader.js expects, so `init({ base: "." })` works after unpacking):
#   pkg/svg/wf_wasm.js, pkg/svg/wf_wasm_bg.wasm   SVG build
#   pkg/png/wf_wasm.js, pkg/png/wf_wasm_bg.wasm   PNG build (fonts are fetched, not embedded)
#   wf-loader.js
#   fonts/                                        the three browser fonts (sans, patrick-hand, mono) and their licences
#   README.md
#
# Environment:
#   VERSION   the version being released (file name)
#   SKIP_WEB_BUILD=1  reuse an existing web/pkg (local testing only)
#   OUT_DIR   where the archive goes (default dist)
set -euo pipefail

: "${VERSION:?}"
cd "$(dirname "$0")/../.."
# shellcheck source=scripts/release/targets.sh
source scripts/release/targets.sh

# Keep in sync with FILES in web/wf-loader.js.
FONT_FILES=(
  LiberationSans-Regular.ttf LiberationSans-Bold.ttf LICENSE-LiberationSans.txt
  PatrickHand-Regular.ttf LICENSE-patrickhand.txt
  ShareTechMono-Regular.ttf LICENSE-sharetechmono.txt
)

if [[ -z "${SKIP_WEB_BUILD:-}" ]]; then
  scripts/build-web.sh
fi

stage="$(mktemp -d)"
mkdir -p "$stage/pkg/svg" "$stage/pkg/png" "$stage/fonts"
for v in svg png; do
  for f in wf_wasm.js wf_wasm_bg.wasm; do
    [[ -s "web/pkg/$v/$f" ]] || { echo "::error::web/pkg/$v/$f is missing: run scripts/build-web.sh."; exit 1; }
    cp "web/pkg/$v/$f" "$stage/pkg/$v/"
  done
done
for f in "${FONT_FILES[@]}"; do
  [[ -s "crates/wf-core/fonts/$f" ]] || { echo "::error::crates/wf-core/fonts/$f is missing."; exit 1; }
  cp "crates/wf-core/fonts/$f" "$stage/fonts/"
done
cp web/wf-loader.js README.md "$stage/"

name="$(browser_asset_name "$VERSION")"
out_dir="${OUT_DIR:-dist}"
mkdir -p "$out_dir"
out="$(cd "$out_dir" && pwd)/${name}"
rm -f "$out"
# macOS tar would add AppleDouble `._*` entries for extended attributes.
export COPYFILE_DISABLE=1
(cd "$stage" && tar -czf "$out" -- wf-loader.js README.md pkg fonts)

expected=(
  README.md wf-loader.js
  pkg/svg/wf_wasm.js pkg/svg/wf_wasm_bg.wasm pkg/png/wf_wasm.js pkg/png/wf_wasm_bg.wasm
)
for f in "${FONT_FILES[@]}"; do expected+=("fonts/$f"); done
list="$(tar -tzf "$out" | grep -v '/$')"
echo "$list"
while IFS= read -r entry; do
  found=""
  for e in "${expected[@]}"; do [[ "$entry" == "$e" ]] && found=1; done
  [[ -n "$found" ]] || { echo "::error::Unexpected entry in ${name}: ${entry}"; exit 1; }
done <<< "$list"
for e in "${expected[@]}"; do
  grep -qxF "$e" <<< "$list" || { echo "::error::${name} is missing ${e}"; exit 1; }
done
ls -l "$out"
