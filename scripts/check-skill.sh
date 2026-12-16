#!/usr/bin/env bash
# Checks the agent skill in skills/wireframe:
#  1. every examples/*.wf renders with no warning on stderr AND `wf --check` finds nothing
#     (no overlap, outside, hidden, text-overflow, no warnings), so the examples model good layouts;
#  2. every example has an image in assets/ and is listed in references/examples.md;
#  3. every fenced ```wf block in the skill markdown renders with no warning.
# All runs pass --no-config so a user config file cannot change the result.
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
checked=0

render() { # name file: no warnings on stderr
  local err
  err=$("$WF" --no-config -f "$2" -o "$tmp/out.png" -x 0.25 2>&1 >/dev/null)
  count=$((count + 1))
  if [ -n "$err" ]; then
    echo "FAIL $1"; echo "$err" | sed 's/^/     /'
    fail=1
  fi
}

findings() { # name file: --check must exit 0
  local out code
  out=$("$WF" --no-config -f "$2" --check 2>&1)
  code=$?
  checked=$((checked + 1))
  if [ "$code" -ne 0 ]; then
    echo "FAIL $1: --check exit $code"; echo "$out" | sed 's/^/     /'
    fail=1
  fi
}

# 1 and 2. example files
for f in skills/wireframe/examples/*.wf; do
  name=$(basename "$f" .wf)
  render "$f" "$f"
  findings "$f" "$f"
  [ -f "skills/wireframe/assets/$name.png" ] || { echo "FAIL $f: no skills/wireframe/assets/$name.png"; fail=1; }
  grep -q "examples/$name.wf" skills/wireframe/references/examples.md || { echo "FAIL $f: not listed in references/examples.md"; fail=1; }
done

# 3. fenced wf blocks in the markdown
for md in skills/wireframe/SKILL.md skills/wireframe/references/*.md; do
  rm -f "$tmp"/block-*.wf
  awk -v out="$tmp/block" '
    /^```wf[ \t]*$/ { inb = 1; n++; file = out "-" n ".wf"; next }
    /^```/ && inb   { inb = 0; close(file); next }
    inb             { print > file }
  ' "$md"
  for b in "$tmp"/block-*.wf; do
    [ -e "$b" ] || continue
    render "$md block $(basename "$b" .wf | sed 's/block-//')" "$b"
  done
done

# 4. local links must resolve inside the skill folder: the skill is installed on its own
#    (skillshare, skills CLIs), so links into the rest of the repo break. Use a GitHub URL.
root=$(cd skills/wireframe && pwd -P)
for md in skills/wireframe/SKILL.md skills/wireframe/references/*.md; do
  dir=$(cd "$(dirname "$md")" && pwd -P)
  for link in $(grep -o '\]([^)#]*' "$md" | sed 's/^](//' | grep -v -E '^(https?:|mailto:|$)'); do
    target="$dir/$link"
    if [ ! -e "$target" ]; then
      echo "FAIL $md: broken link $link"; fail=1; continue
    fi
    real=$(cd "$(dirname "$target")" && pwd -P)
    case "$real/" in
      "$root"/*) ;;
      *) echo "FAIL $md: link $link leaves skills/wireframe (use a GitHub URL)"; fail=1 ;;
    esac
  done
done

if [ "$fail" -eq 0 ]; then
  echo "ok: $count inputs rendered with no warnings, $checked examples pass --check with no findings"
else
  exit 1
fi
