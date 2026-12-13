#!/usr/bin/env bash
# Verifies the examples in docs/wf-language.md.
#
# Every fenced block whose info string is exactly "wf" is rendered to SVG with
# the wf CLI in a temp directory. The check fails if the CLI exits non-zero or
# prints anything to stderr.
#
# Each block is also rendered to PNG (must exit 0), and every in-document link
# ](#anchor) must resolve to a heading.
#
# Marker convention: a fence whose info string is "wf warn" is an
# expected-warning example. It must print at least one "warning:" line to
# stderr and must exit 0. Any other stderr output fails it too.
#
# Usage: scripts/check-spec.sh [path/to/wf]
#   The binary defaults to $WF, then target/release/wf (built if missing).

set -u
cd "$(dirname "$0")/.."

DOC=docs/wf-language.md
WF=${1:-${WF:-target/release/wf}}
if [ ! -x "$WF" ]; then
  cargo build --release -p wf-cli >&2 || exit 2
fi

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# Split the document into $TMP/NNN.wf (+ NNN.warn for expected-warning blocks).
awk -v dir="$TMP" '
  /^```wf( warn)?[ \t]*$/ && !inb {
    inb = 1; n++
    file = sprintf("%s/%03d.wf", dir, n)
    if ($0 ~ /warn/) { printf "" > sprintf("%s/%03d.warn", dir, n) }
    printf "" > file
    startline = NR
    print startline > sprintf("%s/%03d.line", dir, n)
    next
  }
  /^```/ && inb { inb = 0; close(file); next }
  inb { print > file }
' "$DOC"

fail=0
count=0
for f in "$TMP"/*.wf; do
  [ -e "$f" ] || break
  base=${f%.wf}
  id=$(basename "$base")
  line=$(cat "$base.line")
  count=$((count + 1))
  "$WF" --no-config -f "$f" -o "$base.svg" >/dev/null 2>"$base.err"
  code=$?
  if [ $code -ne 0 ]; then
    echo "FAIL block $id (line $line of $DOC): exit code $code"
    cat "$base.err"
    fail=1
  elif [ -e "$base.warn" ]; then
    if ! grep -q '^warning:' "$base.err"; then
      echo "FAIL block $id (line $line of $DOC): expected a warning, got none"
      fail=1
    fi
  elif [ -s "$base.err" ]; then
    echo "FAIL block $id (line $line of $DOC): unexpected stderr"
    cat "$base.err"
    fail=1
  fi
  # The PNG path must work too (it fails on invalid SVG that the SVG path accepts).
  if ! "$WF" --no-config -f "$f" -o "$base.png" >/dev/null 2>"$base.png.err"; then
    echo "FAIL block $id (line $line of $DOC): PNG output failed"
    cat "$base.png.err"
    fail=1
  fi
done

# Every in-document link "](#anchor)" must match a heading (GitHub slug rules).
awk '
  /^```/ { infence = !infence; next }
  infence { next }
  /^#+ / {
    h = $0; sub(/^#+ +/, "", h); h = tolower(h)
    gsub(/[^a-z0-9 _-]/, "", h); gsub(/ /, "-", h)
    n = seen[h]++; if (n > 0) h = h "-" n
    ok[h] = 1
  }
  {
    s = $0
    while (match(s, /\]\(#[^)]*\)/)) {
      a = substr(s, RSTART + 3, RLENGTH - 4)
      links[++nl] = a; at[nl] = NR
      s = substr(s, RSTART + RLENGTH)
    }
  }
  END {
    bad = 0
    for (i = 1; i <= nl; i++) if (!(links[i] in ok)) { printf "FAIL: line %d: no heading for link #%s\n", at[i], links[i]; bad = 1 }
    exit bad
  }
' "$DOC" || fail=1

if [ $count -eq 0 ]; then
  echo "FAIL: no wf blocks found in $DOC"
  exit 1
fi
if [ $fail -eq 0 ]; then
  echo "OK: $count wf blocks in $DOC rendered cleanly (SVG and PNG), all anchors resolve"
fi
exit $fail
