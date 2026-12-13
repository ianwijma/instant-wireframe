#!/usr/bin/env bash
# Release workflow, `package` job: builds wf for TARGET and writes dist/wf-<VERSION>-<TARGET>.tar.gz holding the
# binary and README.md.
#
# Environment:
#   VERSION   the version being released (must equal the workspace version in Cargo.toml)
#   TARGET    a Rust target triple from scripts/release/targets.sh
set -euo pipefail

: "${VERSION:?}" "${TARGET:?}"
cd "$(dirname "$0")/../.."
# shellcheck source=scripts/release/targets.sh
source scripts/release/targets.sh

[[ -s README.md ]] || { echo "::error::README.md is missing or empty."; exit 1; }

cargo build --release --locked -p wf-cli --target "$TARGET"

bin="target/${TARGET}/release/wf"
stage="$(mktemp -d)"
cp "$bin" README.md "$stage/"

name="$(asset_name "$VERSION" "$TARGET")"
mkdir -p dist
out="$PWD/dist/${name}"
rm -f "$out"
# macOS tar would add AppleDouble `._*` entries for extended attributes.
export COPYFILE_DISABLE=1
(cd "$stage" && tar -czf "$out" -- wf README.md)

list="$(tar -tzf "$out")"
echo "$list"
while IFS= read -r entry; do
  case "$entry" in
    wf | README.md) ;;
    *) echo "::error::Unexpected entry in ${name}: ${entry}"; exit 1 ;;
  esac
done <<< "$list"

# The binary must report the version being released. A cross-built target (x86_64 macOS on an arm64 runner) may not
# run here: that is a warning, not a failure.
case "$TARGET" in
  x86_64-*) arch=x86_64 ;;
  aarch64-*) arch=aarch64 ;;
esac
host="$(uname -m)"
[[ "$host" == arm64 ]] && host=aarch64
if said="$("$stage/wf" --version 2>&1)"; then
  [[ "$said" == "wf ${VERSION}" ]] || { echo "::error::wf says '${said}', expected 'wf ${VERSION}'"; exit 1; }
  echo "ok: ${said}"
elif [[ "$arch" == "$host" ]]; then
  echo "::error::The built wf does not run: ${said}"
  exit 1
else
  echo "::warning::Could not run the ${TARGET} binary on this ${host} runner; skipped the checks."
  ls -l "$out"
  exit 0
fi

# Smoke test: render a PNG and check its signature.
smoke="$(mktemp -d)"
"$stage/wf" "phone; nav Inbox; btn 16 700 374 748 Send" -o "$smoke/smoke.png"
[[ "$(head -c 4 "$smoke/smoke.png" | tail -c 3)" == "PNG" ]] || { echo "::error::wf did not write a PNG"; exit 1; }
echo "ok: rendered a PNG"
ls -l "$out"
