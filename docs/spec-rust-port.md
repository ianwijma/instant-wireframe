# Spec: Rust port + WASM size matrix

Repo: the repository root. Decisions: docs/decisions.md (read it). Do not commit.
Scratch (all long command output goes here, then grep it): a local scratch directory ($SCRATCH).

## Rules (hard)
- Create/edit files ONLY with Read/Edit/Write tools. Never sed/awk/perl/python/node/tee/heredoc/`>` into source or doc files. Running the committed scripts to produce build output, downloads and measurement result files (size-matrix.json, md tables) is fine. `cp`/`curl -o` of binary font files is fine.
- Never print >50 lines to your context: redirect cargo/test output to a file in the scratch dir and grep.
- Leave explore/ untouched. No servers. Product choices not covered here: stop and report `QUESTION:`. Two failed tries on a technical blocker: report `BLOCKED:`.

## Part 1: workspace
Root `Cargo.toml` workspace: crates/wf-core, crates/wf-cli, crates/wf-wasm.
Profiles: `[profile.release]` strip=true. `[profile.wasm]` inherits release: opt-level="z", lto=true, codegen-units=1, panic="abort", strip=true.
.gitignore: target/, node_modules/, pkg/, out/.

### wf-core (faithful port of explore/wf.js, ~440 lines; port line by line)
- `parse`, `render(src, &Opts{style, seed, scale, pad, id}) -> Rendered{svg,width,height,warnings,style}`, `sheet(src, &SheetOpts{styles, seed, scale, cols})`, `render_auto(src, style_arg: Option<&str>, seed, scale)` that does the CLI logic: `all` or comma list -> sheet, else render.
- Same commands, aliases, presets, flags (.b .c .r .m .f .o .d .s .on .n .zN .rN .NUM), docking, grid units `g`, `z`, `dim`, `blur`, quoted labels, `#` comments, `;` separators, warnings text.
- mulberry32 PRNG ported exactly (u32 wrapping math), default seed 7; `f1` rounding like JS `Math.round(v*10)/10` (round half up, not half away from zero, matters for negatives); number formatting must print `12` not `12.0`.
- SVG font-family strings identical to JS (SANS, MONO, per-style).
- Features:
  - styles: `style-clean style-sketch style-drawn style-blueprint style-dark style-whiteboard style-notebook style-terminal style-blocks style-spec style-bold`, `all-styles` = all. Compiled-out style names are unknown -> fall back to first compiled style (BASE = clean values stay as the base struct). Style list order as in JS.
  - `png`: optional deps `resvg` (default-features=false, features=["text"]; NO system-fonts, NO memmap, NO raster-images) and tiny-skia with PNG encode if needed. Provides `FontSet` (wraps fontdb) with `new()` (adds embedded fonts per feature), `add_font(bytes)`, and `render_png(svg, scale, &FontSet) -> Result<Vec<u8>>`. Default family "Liberation Sans"; set fontdb serif/sans/mono/cursive families to the embedded fonts that exist. Never call load_system_fonts.
  - fonts: `font-sans` (Liberation Sans Regular + Bold), `font-mono` (Share Tech Mono), `font-patrick-hand`, `font-indie-flower`, `font-kalam`, `font-permanent-marker`, `all-fonts`. Each = `include_bytes!` under cfg. Fonts only matter with `png`.
  - default features of wf-core: `all-styles`.
- Fonts live in crates/wf-core/fonts/: copy the 5 TTFs from explore/fonts, and download Liberation Sans 2.x (SIL OFL 1.1) Regular+Bold from github.com/liberationfonts/liberation-fonts releases (it is the family the reference renders used). Add OFL/licence text files next to them where obtainable.
- Tests: parser unit tests (sizes, presets, aliases, flags, docking, warnings, comments, quoted labels, z order) and an integration smoke test rendering every explore/examples/*.wf in every style with zero warnings (and with png feature, rasterising one per style succeeds).

### wf-cli
Binary `wf`, depends on wf-core with all-styles, png, all-fonts. Flags exactly like explore/cli.js (positional text joined, -f, stdin, -s style|all|a,b, -o .png/.svg/- default wf.png, -x, --seed, --time, -h). Warnings to stderr as `warning: ...`. Prints absolute out path to stdout unless `-o -`.

### wf-wasm
cdylib + wasm-bindgen. Exports: `render_svg(src, style?: string, seed?: number) -> {svg, width, height, warnings}`, `register_font(bytes: Uint8Array)`, `render_png(src, style?, scale?, seed?) -> Uint8Array` (cfg png). A thread_local FontSet. Features pass through (`png`, each style, `all-styles`, each font, `all-fonts`), default-features none. Keep deps minimal (no serde unless needed; js_sys::Object/Reflect is fine).

### Visual check
`cargo run --release -p wf-cli -- -f explore/examples/inbox.wf -s all -o out/rust-styles-inbox.png`, same for modal.wf -> out/rust-styles-modal.png. Read both images and explore/out/styles-inbox.png, styles-modal.png; fix visible differences (wobble pattern may differ).

## Part 2: size matrix
`scripts/size-matrix.sh` (bash, re-runnable). Uses: cargo build --target wasm32-unknown-unknown --profile wasm -p wf-wasm --no-default-features --features ...; wasm-bindgen --target web --out-dir <scratch>/pkg/<cfg>; wasm-opt -Oz (binaryen v120 at /usr/bin/wasm-opt; enable features the wasm needs, e.g. --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext if required). Measure raw, gzip -9, brotli q11 (via `node -e` zlib.brotliCompressSync; no brotli CLI) for .wasm and the JS glue.
Matrix: output {svg, svg+png} x styles {clean, sketch, terminal, all} x fonts {none, sans, patrick-hand, mono, sans+patrick+mono, all-fonts}. SVG-only: fonts none only (SVG path never uses fonts; text width is estimated) -> 4 builds; PNG: 24 builds.
Also: each font file raw/gzip/brotli/woff2 (woff2 via npx package e.g. `ttf2woff2` or `woff2_compress`, into scratch; state whether resvg/fontdb accepts woff2 — test it); scenarios (embedded vs fetched, first-use total bytes, use brotli and gzip); native `wf` release stripped size; explore/wf.js minified with `npx esbuild --minify` + gzip/brotli; `twiggy top` (cargo install twiggy if quick) on the PNG all-styles no-font build, 3-4 lines.
Output: script writes docs/size-matrix.json (array of {output, styles, fonts, wasm_raw, wasm_gz, wasm_br, wasm_opt_raw?, js_raw, js_gz, js_br}); docs/size-matrix.md written with the Write tool from those numbers: compact tables, exact toolchain/flags used.
