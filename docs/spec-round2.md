# Spec round 2: browser split, speed, self-drawn charts, README

Repo: the repository root. Read docs/decisions.md (#6-9) and docs/open-questions.md first. Round 1 spec: docs/spec-rust-port.md (its Rules section still applies in full). Do not commit.
Scratch (long output goes here, then grep): a local scratch directory ($SCRATCH).

## Rules (hard)
- Create/edit files ONLY with Read/Edit/Write. No sed/awk/perl/python/node/tee/heredoc/`>` into source or doc files. Committed scripts may write generated output (build output, results JSON, docs/charts/*, .wf chart sources, images). Scripts must NOT rewrite hand-written files (README.md, *.md docs written by hand, source).
- Never print >50 lines into your context.
- OPEN, do not decide: how fonts reach the browser PNG build. Support all four strategies, measure them, recommend nothing as final.
- Servers only inside a bench script, started and stopped by it. Nothing left running.
- Product choices not covered here -> `QUESTION:`; technical blocker after two tries -> `BLOCKED:`.

## A. Browser packaging (crates/wf-wasm, web/)
- `scripts/build-web.sh`: builds wf-wasm twice with `--profile wasm`, wasm-bindgen `--target web`, wasm-opt -Oz (same flags as scripts/size-matrix.sh):
  - `web/pkg/svg/` features `all-styles` (no png)
  - `web/pkg/png/` features `all-styles,png` (no embedded fonts)
  - copies crates/wf-core/fonts/*.ttf to `web/fonts/`. (web/pkg/ and web/fonts/ are build output; add web/fonts/ to .gitignore.)
- `web/wf-loader.js` (hand-written ES module, small, no deps):
  - `init({base})` loads the svg build. `renderSvg(src, {style, seed})` -> `{svg,width,height,warnings}`.
  - `renderPng(src, {style, scale, seed})` -> `Promise<Uint8Array>`: loads png build on first call; works out the fonts the style(s) need (map below; `all` or `a,b` = union + sans for captions); fetches missing fonts from `${base}/fonts/` in parallel with the png wasm; registers them; renders.
  - `preload({png: bool, fonts: [names]})` starts those downloads now and returns a promise.
  - `addFont(name, bytes)` page-provided bytes (registered once png build is up; queued before).
  - `fontsFor(style)` exported. Font names: `sans` (Liberation Sans R+B, 2 files), `mono`, `patrick-hand`, `indie-flower`, `kalam`, `permanent-marker`.
  - Style -> fonts: clean/dark/blocks/bold: sans; spec: sans+mono; blueprint/terminal: mono; sketch: patrick-hand; drawn: indie-flower; whiteboard: permanent-marker; notebook: kalam. Verify against wf-core.
  - Fonts already embedded in a build are not fetched (wasm exports a list of embedded font names).
- Keep per-font embed features working (size-matrix.sh must still run).

## B. Speed (`scripts/bench-speed.sh` + `scripts/bench/*`)
Writes docs/speed.json (generated) and docs/speed.md (hand-written with Write from the numbers, or generated; either is fine but say which).
- speed.json: array of records `{group, name, value, unit, kind: "measured"|"modelled", runs?, notes?}`. Groups: `native`, `browser-init`, `browser-render`, `font-register`, `first-png` (measured, local), `first-png-modelled` (name includes link speed, e.g. "on-demand @10Mbit"). Values in ms.
- Native: `target/release/wf`, whole-command wall time, median of >=9 runs (hyperfine if present, else a loop): inbox.wf -> png and -> svg, clean and sketch; modal.wf png (blur); inbox clean png -x 0.5.
- Browser: headless Chromium via playwright (module path from `PLAYWRIGHT_MODULE`), `executablePath` from `CHROME_PATH`. A tiny node static server inside the bench (serves web/ + bench page, gzip or brotli encoding on), closed at the end. Bench page lives in scripts/bench/.
  - Cold = new browser context, empty cache. Warm = reload in the same context (HTTP cache + compiled-code cache). Medians over >=9 repeats.
  - Measure: svg build fetch+compile+instantiate; png build same; first SVG render; steady SVG render (median of 50); first and steady PNG render for clean and sketch (inbox.wf); font registration per font (bytes already in memory).
  - Time-to-first-PNG (inbox.wf, clean and sketch), from the `renderPng` call with svg build already up, and also from navigation start, for: (1) embedded (extra builds with font-sans / font-patrick-hand embedded, built by the bench into scratch), (2) on-demand fetch at first render, (3) pre-fetched in parallel with the svg wasm at page start (preload), (4) provided by the page (bytes already in a JS ArrayBuffer).
  - Modelled: 10 Mbit/s and 50 Mbit/s, 50 ms RTT per request (state it), brotli sizes from the actual files, parallel requests = max, serial = sum, plus measured local compute. Formula written in speed.md. Mark every modelled number "modelled".
  - State machine (AMD Ryzen 9 7945HX, 16 threads, Linux), Chromium version, measured vs modelled.

## C. Charts drawn by the tool (`scripts/charts.mjs` or .sh)
- Reads docs/size-matrix.json, docs/size-matrix-extras.json, docs/speed.json; writes docs/charts/<name>.wf and renders each with `target/release/wf -s clean -o docs/charts/<name>.svg`. Missing input file -> skip that chart with a message.
- Horizontal bar charts using existing commands only (`s W H` or `WxH`, `b ... .f`, `t ... .r/.c/.b/.m`, `l`, `n`). Real labels, value text at bar end, title, unit. If the existing commands cannot make a decent labelled chart: small fixes to existing behaviour are allowed; new syntax is not -> `QUESTION:` with what is missing.
- Charts: (1) browser download size by configuration (gzip + brotli; svg build, png build, fonts); (2) time-to-first-PNG by font strategy (measured; modelled 10/50 Mbit); (3) native CLI times; (4) a small "summary" chart/table image if useful.
- Also renders `explore/examples/inbox.wf -s all` to `docs/img/styles-inbox.png` (PNG so viewers need no fonts).

## D. README.md (hand-written with Write; keep line 1 icon `<img src="assets/icon.svg" ...>`)
What it is (1-2 lines), build/install, CLI examples + flags table, browser usage with wf-loader.js (svg default, png on demand, preload, addFont), command list table (short), styles image, "Size and speed" with the charts and a short note on machine/date. Numbers only through the generated charts (they stay current); any number written in text must come from the docs and carry "as of <date>". Short sentences, no prose walls.
`scripts/refresh-docs.sh` = build-web + size-matrix + bench-speed + charts. Documented in README.

## E. Check
Render one chart svg and docs/img/styles-inbox.png to out/ as PNG (`wf` can't take SVG input; use resvg CLI at ~/.cargo/bin/resvg or Chromium screenshot), look at them, fix ugliness.
