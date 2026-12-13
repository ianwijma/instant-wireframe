#!/usr/bin/env bash
# WASM size matrix. Re-runnable. Writes docs/size-matrix.json (builds) and
# docs/size-matrix-extras.json (fonts, scenarios, native CLI, wf.js, versions).
# docs/size-matrix.md is written by hand from those numbers.
#
# Env: SCRATCH=<dir> (default target/size-matrix), SKIP_BUILDS=1 reuses $SCRATCH/builds.ndjson.
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
S=${SCRATCH:-$ROOT/target/size-matrix}
mkdir -p "$S/pkg" "$S/tools" "$S/woff2"
FONTS=$ROOT/crates/wf-core/fonts
TARGET_WASM=target/wasm32-unknown-unknown/wasm/wf_wasm.wasm
OPT_FLAGS=(-Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-multivalue --enable-reference-types)

# ---- measuring helpers -------------------------------------------------------
rawsize() { stat -c %s "$1"; }
gzsize() { gzip -9 -c "$1" | wc -c; }
brsize() {
  node -e 'const fs=require("fs"),z=require("zlib");
const b=fs.readFileSync(process.argv[1]);
process.stdout.write(String(z.brotliCompressSync(b,{params:{[z.constants.BROTLI_PARAM_QUALITY]:11,[z.constants.BROTLI_PARAM_SIZE_HINT]:b.length}}).length))' "$1"
}
# "raw gz br" for a file
sizes3() { echo "$(rawsize "$1") $(gzsize "$1") $(brsize "$1")"; }

# ---- tools in scratch (no repo files touched) ---------------------------------
if [ ! -x "$S/tools/node_modules/.bin/esbuild" ] || [ ! -x "$S/tools/node_modules/.bin/ttf2woff2" ]; then
  (cd "$S/tools" && { [ -f package.json ] || npm init -y >/dev/null; } && npm i ttf2woff2 esbuild >"$S/tools/npm.log" 2>&1)
fi
command -v twiggy >/dev/null || cargo install twiggy >"$S/twiggy-install.log" 2>&1

# ---- the matrix ---------------------------------------------------------------
style_feat() { case $1 in all) echo all-styles ;; *) echo "style-$1" ;; esac; }
font_feat() {
  case $1 in
    none) echo "" ;;
    sans) echo font-sans ;;
    patrick-hand) echo font-patrick-hand ;;
    mono) echo font-mono ;;
    sans+patrick+mono) echo font-sans,font-patrick-hand,font-mono ;;
    all-fonts) echo all-fonts ;;
  esac
}

build_one() { # output styles fonts
  local output=$1 styles=$2 fonts=$3 feats cfg out
  feats=$(style_feat "$styles")
  [ "$output" = svg+png ] && feats="png,$feats"
  [ -n "$(font_feat "$fonts")" ] && feats="$feats,$(font_feat "$fonts")"
  cfg="$output-$styles-$fonts"
  out=$S/pkg/$cfg
  echo ">> $cfg  [$feats]" >&2
  cargo build --target wasm32-unknown-unknown --profile wasm -p wf-wasm --no-default-features --features "$feats" >"$S/cargo-$cfg.log" 2>&1
  rm -rf "$out"
  wasm-bindgen --target web --no-typescript --out-dir "$out" "$TARGET_WASM" >"$S/bindgen-$cfg.log" 2>&1
  wasm-opt "${OPT_FLAGS[@]}" "$out/wf_wasm_bg.wasm" -o "$out/wf_wasm_bg.opt.wasm"
  local pre opt_raw gz br jr jgz jbr
  pre=$(rawsize "$out/wf_wasm_bg.wasm")
  read -r opt_raw gz br <<<"$(sizes3 "$out/wf_wasm_bg.opt.wasm")"
  read -r jr jgz jbr <<<"$(sizes3 "$out/wf_wasm.js")"
  printf '{"output":"%s","styles":"%s","fonts":"%s","features":"%s","wasm_raw":%s,"wasm_opt_raw":%s,"wasm_gz":%s,"wasm_br":%s,"js_raw":%s,"js_gz":%s,"js_br":%s}\n' \
    "$output" "$styles" "$fonts" "$feats" "$pre" "$opt_raw" "$gz" "$br" "$jr" "$jgz" "$jbr" >>"$S/builds.ndjson.new"
}

if [ -z "${SKIP_BUILDS:-}" ]; then
  : >"$S/builds.ndjson.new"
  for st in clean sketch terminal all; do build_one svg "$st" none; done
  for st in clean sketch terminal all; do
    for fo in none sans patrick-hand mono sans+patrick+mono all-fonts; do build_one svg+png "$st" "$fo"; done
  done
  mv "$S/builds.ndjson.new" "$S/builds.ndjson"
fi
node -e 'const fs=require("fs");const l=fs.readFileSync(process.argv[1],"utf8").trim().split("\n").map(x=>JSON.parse(x));
fs.writeFileSync(process.argv[2],JSON.stringify(l,null,1)+"\n")' "$S/builds.ndjson" "$ROOT/docs/size-matrix.json"

# ---- extras -------------------------------------------------------------------
X=$S/extras.ndjson
: >"$X"
add() { echo "$1" >>"$X"; }

# fonts: ttf and woff2
for f in "$FONTS"/*.ttf; do
  n=$(basename "$f" .ttf)
  "$S/tools/node_modules/.bin/ttf2woff2" <"$f" >"$S/woff2/$n.woff2"
  read -r r g b <<<"$(sizes3 "$f")"
  read -r wr wg wb <<<"$(sizes3 "$S/woff2/$n.woff2")"
  add "{\"kind\":\"font\",\"name\":\"$n\",\"ttf_raw\":$r,\"ttf_gz\":$g,\"ttf_br\":$b,\"woff2_raw\":$wr,\"woff2_gz\":$wg,\"woff2_br\":$wb}"
done

# does resvg/fontdb accept woff2?
CARGO_TARGET_DIR="$S/probe-target" cargo build --release --manifest-path "$ROOT/scripts/woff2-probe/Cargo.toml" >"$S/probe-build.log" 2>&1
rm -f "$ROOT/scripts/woff2-probe/Cargo.lock"
P="$S/probe-target/release/woff2-probe"
ttf_faces=$("$P" "$FONTS/PatrickHand-Regular.ttf" | sed 's/.*=//')
woff2_faces=$("$P" "$S/woff2/PatrickHand-Regular.woff2" | sed 's/.*=//')
add "{\"kind\":\"woff2_probe\",\"ttf_faces_after_add\":$ttf_faces,\"woff2_faces_after_add\":$woff2_faces}"

# native CLI
cargo build --release -p wf-cli >"$S/cargo-native.log" 2>&1
read -r r g b <<<"$(sizes3 target/release/wf)"
add "{\"kind\":\"native\",\"raw\":$r,\"gz\":$g,\"br\":$b}"

# JS reference
"$S/tools/node_modules/.bin/esbuild" explore/wf.js --minify --outfile="$S/wf.min.js" >"$S/esbuild.log" 2>&1
read -r r g b <<<"$(sizes3 explore/wf.js)"
read -r mr mg mb <<<"$(sizes3 "$S/wf.min.js")"
add "{\"kind\":\"wfjs\",\"src_raw\":$r,\"src_gz\":$g,\"src_br\":$b,\"min_raw\":$mr,\"min_gz\":$mg,\"min_br\":$mb}"

# twiggy on png + all-styles + no fonts (names kept, separate target dir)
CARGO_TARGET_DIR="$S/twiggy-target" CARGO_PROFILE_WASM_STRIP=none \
  cargo build --target wasm32-unknown-unknown --profile wasm -p wf-wasm --no-default-features --features png,all-styles >"$S/cargo-twiggy.log" 2>&1
# bindgen + wasm-opt -g --strip-dwarf keeps names but drops DWARF, so twiggy shows code/data only
wasm-bindgen --target web --no-typescript --out-dir "$S/twiggy-pkg" "$S/twiggy-target/wasm32-unknown-unknown/wasm/wf_wasm.wasm" >/dev/null 2>&1
wasm-opt "${OPT_FLAGS[@]}" -g --strip-dwarf "$S/twiggy-pkg/wf_wasm_bg.wasm" -o "$S/twiggy.opt.wasm"
twiggy top -n 16 "$S/twiggy.opt.wasm" | cut -c1-230 | sed 's/\[[0-9a-f]\{16\}\]//g' >"$S/twiggy-top.txt"
# shallow bytes grouped by leading crate/path segment
twiggy top -n 100000 --format csv "$S/twiggy.opt.wasm" >"$S/twiggy-all.csv"
node -e 'const l=require("fs").readFileSync(process.argv[1],"utf8").trim().split("\n").slice(1);const g={};let t=0;
for(const x of l){const m=x.match(/^(.*),(\d+),[\d.]+,,$/);if(!m)continue;const b=+m[2];t+=b;
 let n=m[1].replace(/^"/,"").replace(/"$/,"").replace(/^<+/,"");
 let k=n.startsWith("data segment")?"data segments":n.includes("function names")?"name section (not shipped)":(n.match(/^([A-Za-z_][A-Za-z0-9_]*)(\[[0-9a-f]+\])?::/)||[,"other"])[1];
 g[k]=(g[k]||0)+b;}
for(const [k,v] of Object.entries(g).sort((a,b)=>b[1]-a[1]).slice(0,14))console.log(String(v).padStart(9),(100*v/t).toFixed(1).padStart(5)+"%",k);console.log(String(t).padStart(9),"total")' "$S/twiggy-all.csv" >"$S/twiggy-crates.txt"

# versions
ver() { "$@" 2>&1 | head -1; }
rv=$(grep -A1 'name = "resvg"' Cargo.lock | tail -1 | cut -d'"' -f2)
tv=$(grep -A1 'name = "tiny-skia"' Cargo.lock | tail -1 | cut -d'"' -f2)
j() { node -e 'process.stdout.write(JSON.stringify(process.argv[1]))' -- "$1"; }
add "{\"kind\":\"versions\",\"rustc\":$(j "$(ver rustc -V)"),\"cargo\":$(j "$(ver cargo -V)"),\"wasm_bindgen\":$(j "$(ver wasm-bindgen -V)"),\"wasm_opt\":$(j "$(ver wasm-opt --version)"),\"twiggy\":$(j "$(ver twiggy --version)"),\"node\":$(j "$(ver node -v)"),\"esbuild\":$(j "$("$S/tools/node_modules/.bin/esbuild" --version)"),\"ttf2woff2\":$(j "$(node -p 'require(process.argv[1]).version' "$S/tools/node_modules/ttf2woff2/package.json")"),\"gzip\":$(j "$(ver gzip --version)"),\"resvg\":\"$rv\",\"tiny_skia\":\"$tv\",\"cargo_profile_wasm\":\"inherits release; opt-level=z lto=true codegen-units=1 panic=abort strip=true\",\"wasm_opt_flags\":$(j "${OPT_FLAGS[*]}"),\"wasm_bindgen_flags\":\"--target web --no-typescript\",\"brotli\":\"node zlib.brotliCompressSync quality 11, default lgwin\",\"gzip_flags\":\"-9\"}"

# scenarios + merge
node -e '
const fs=require("fs");
const builds=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));
const ex=fs.readFileSync(process.argv[2],"utf8").trim().split("\n").map(x=>JSON.parse(x));
const b=(o,s,f)=>builds.find(x=>x.output===o&&x.styles===s&&x.fonts===f);
const font=n=>ex.find(x=>x.kind==="font"&&x.name===n);
const tot=(bs,fs_)=>{const r={};for(const c of ["gz","br"]){
 r[c]=bs.reduce((a,x)=>a+x["wasm_"+c]+x["js_"+c],0)+fs_.reduce((a,x)=>a+x["ttf_"+c],0);}return r;};
const F=(...n)=>n.map(font);
const sc=[];
const S=(name,desc,bs,fs_,extra)=>sc.push({name,desc,first_use:tot(bs,fs_),...(extra||{})});
S("svg-clean","SVG only, 1 style",[b("svg","clean","none")],[]);
S("svg-all","SVG only, all 11 styles",[b("svg","all","none")],[]);
S("png-clean-sans-embedded","PNG, clean, Liberation Sans embedded",[b("svg+png","clean","sans")],[]);
S("png-all-embedded","PNG, all styles, all fonts embedded",[b("svg+png","all","all-fonts")],[]);
S("png-all-fetch-3","PNG, all styles, no embedded fonts, fetch sans(R+B)+patrick+mono as TTF",[b("svg+png","all","none")],F("LiberationSans-Regular","LiberationSans-Bold","PatrickHand-Regular","ShareTechMono-Regular"));
S("png-all-fetch-all","PNG, all styles, no embedded fonts, fetch all 7 TTFs",[b("svg+png","all","none")],F(...ex.filter(x=>x.kind==="font").map(x=>x.name)));
S("png-clean-fetch-sans","PNG, clean, no embedded fonts, fetch Liberation Sans R+B",[b("svg+png","clean","none")],F("LiberationSans-Regular","LiberationSans-Bold"));
S("svg-all-then-png-lazy","SVG all styles first; on first PNG fetch PNG wasm (all styles, no fonts)+3 fonts (total after first PNG)",[b("svg","all","none"),b("svg+png","all","none")],F("LiberationSans-Regular","LiberationSans-Bold","PatrickHand-Regular","ShareTechMono-Regular"));
fs.writeFileSync(process.argv[3],JSON.stringify({generated:new Date().toISOString().slice(0,10),
 versions:ex.find(x=>x.kind==="versions"),fonts:ex.filter(x=>x.kind==="font"),woff2_probe:ex.find(x=>x.kind==="woff2_probe"),
 native:ex.find(x=>x.kind==="native"),wfjs:ex.find(x=>x.kind==="wfjs"),scenarios:sc},null,1)+"\n");
' "$ROOT/docs/size-matrix.json" "$X" "$ROOT/docs/size-matrix-extras.json"

echo "done: docs/size-matrix.json docs/size-matrix-extras.json (twiggy: $S/twiggy-top.txt)"
