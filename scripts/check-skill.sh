#!/usr/bin/env bash
# Renders every skills/wireframe/examples/*.wf and every fenced ```wf block in the skill
# markdown. Fails on any warning, any error, and on any example without a PNG in assets/.
# Uses $WF, else target/release/wf, else wf from PATH.
set -u
cd "$(dirname "$0")/.."

WF="${WF:-}"
if [ -z "$WF" ]; then
  if [ -x target/release/wf ]; then WF=target/release/wf; else WF=$(command -v wf || true); fi
fi
[ -n "$WF" ] || { echo "no wf binary: run cargo build --release -p wf-cli" >&2; exit 2; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
count=0

check() { # name file
  local err
  err=$("$WF" -f "$2" -o "$tmp/out.png" -x 0.25 2>&1 >/dev/null)
  count=$((count + 1))
  if [ -n "$err" ]; then
    echo "FAIL $1"; echo "$err" | sed 's/^/     /'
    fail=1
  fi
}

# 1. example files, and each must have a rendered image
for f in skills/wireframe/examples/*.wf; do
  check "$f" "$f"
  [ -f "skills/wireframe/assets/$(basename "$f" .wf).png" ] || { echo "FAIL $f: no skills/wireframe/assets/$(basename "$f" .wf).png"; fail=1; }
done

# 1b. references/examples.md must show each example file unchanged (no drift)
for f in skills/wireframe/examples/*.wf; do
  case "$(basename "$f")" in gallery.wf|style-demo.wf) continue ;; esac
  while IFS= read -r line; do
    [ -n "$line" ] || continue
    grep -qxF -- "$line" skills/wireframe/references/examples.md || { echo "FAIL $f: line not in references/examples.md: $line"; fail=1; }
  done < "$f"
done

# 2. fenced wf blocks in the markdown
for md in skills/wireframe/SKILL.md skills/wireframe/references/*.md; do
  n=0
  awk -v out="$tmp/block" -v md="$md" '
    /^```wf[ \t]*$/ { inb = 1; n++; file = out "-" n ".wf"; next }
    /^```/ && inb   { inb = 0; close(file); next }
    inb             { print > file }
  ' "$md"
  for b in "$tmp"/block-*.wf; do
    [ -e "$b" ] || continue
    n=$((n + 1))
    check "$md block $(basename "$b" .wf | sed 's/block-//')" "$b"
    rm -f "$b"
  done
done

if [ "$fail" -eq 0 ]; then echo "ok: $count inputs rendered with no warnings"; else exit 1; fi
