<img src="assets/icon.svg" width="64" height="64" alt="">

# instant-wireframe

Text in, wireframe image out. One Rust core, a CLI (`wf`) and a WASM build for the browser.

Created in [T3 Code](https://t3.codes).

![All styles](docs/img/styles-inbox.png)

## Install

Linux (x86_64, aarch64) and macOS (Intel, Apple silicon):

```sh
curl -fsSL https://raw.githubusercontent.com/ianwijma/instant-wireframe/main/install.sh | bash
```

It downloads the latest release, checks it against `SHA256SUMS` and puts `wf` in `~/.local/bin`.

| Flag | Variable | Effect |
|---|---|---|
| `--pre` | `WF_PRE=1` | also consider pre-releases |
| `--version X.Y.Z` | `WF_VERSION` | install exactly this version |
| `--dir PATH` | `WF_INSTALL_DIR` | install into `PATH` (default `~/.local/bin`) |
| `--no-modify-path` | `WF_NO_MODIFY_PATH=1` | leave your shell startup file alone |

The latest version is looked up through the GitHub API; when its anonymous rate limit is used up, the installer falls back to the `releases/latest` redirect. `--pre` has no fallback: use `--version`, or set `GITHUB_TOKEN` (or `GH_TOKEN`), which is sent to `api.github.com` only.

By hand: take the files from the [latest release](https://github.com/ianwijma/instant-wireframe/releases/latest).

| File | What |
|---|---|
| `wf-<version>-<target>.tar.gz` | the `wf` binary. Targets: `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `x86_64-apple-darwin`, `aarch64-apple-darwin` |
| `wf-browser-<version>.tar.gz` | browser bundle: both WASM builds, `wf-loader.js`, three fonts with licences. Unpack and serve it, `init({ base: '.' })` |
| `SHA256SUMS` | check with `sha256sum -c SHA256SUMS --ignore-missing` |

## Build and install

```sh
cargo build --release -p wf-cli      # target/release/wf
cargo install --path crates/wf-cli   # or install it
cargo test --workspace
scripts/build-web.sh                 # browser build into web/pkg and web/fonts
```

## CLI

```sh
wf "phone; nav Inbox; btn 16 700 374 748 Send" -o inbox.png
wf -f screen.wf -s sketch -o screen.png
cat screen.wf | wf -s blueprint -o - > screen.png
wf -f screen.wf -s all -o styles.png
```

| Flag | Meaning |
|---|---|
| `-f <file>` | read the description from a file (else argument, else stdin) |
| `-s <style>` | one style, `a,b` for several, or `all` for a sheet. An unknown name warns and is skipped |
| `-o <file>` | `.png` or `.svg`; `-` writes to stdout (default `wf.png`) |
| `-x <scale>` | pixel scale, `2` sharp, `0.5` small (0.05 to 16) |
| `--seed <n>` | change the hand-drawn wobble |
| `--time` | print timings to stderr |
| `validate` | first argument: `wf validate [file.wf]` reports problems and writes no image (no `-o`) |
| `--json` | with `validate`: the report as JSON |
| `--items` | with `validate`: also list every item with its rectangle |
| `--no-config` | ignore the [config file](#configuration) |
| `-V` | print the version |
| `-h` | help |

Styles: clean, sketch, drawn, blueprint, dark, whiteboard, notebook, terminal, blocks, spec, bold.

Problems in the input are warnings on stderr, never errors, printed as rustc-style blocks (see below). Values over a limit are clamped with a warning (canvas up to 8192 px, 10,000 statements, 1 MiB of source).

## Check before you look

`wf validate` lays the wireframe out and reports what is wrong, so you do not have to look at the image. Run it after every edit and fix what it lists; only then render.

```sh
wf validate screen.wf          # one block per finding or warning, then a summary
wf validate --json screen.wf   # the same as JSON for scripts and agents
wf validate --items screen.wf  # also every item with its rectangle
```

```text
warning: unknown command "buton"
 --> login.wf:4:3
  |
4 |   buton "Sign in"
  |   ^^^^^ not a known element
  |
  = help: did you mean `button`?

overlap: btn "Save" overlaps b "Card"
  --> login.wf:12:1
   |
12 | btn 16 700 374 748 Save
   | ^^^^^^^^^^^^^^^^^^^^^^^ overlaps `b` at line 9
   |
   = help: move or resize one of them

check: 2 findings (1 overlap, 0 outside, 1 text-overflow, 0 hidden), 1 warnings, 14 items, width: glyphs
```

Findings: `overlap` (two boxes cross, neither holds the other), `outside` (partly or fully off the canvas), `hidden` (a docked bar painted later covers it), `text-overflow` (a label is wider than its shape). Text is measured with the embedded fonts (`width: glyphs`); the library alone estimates (`width: estimate`).

Exit codes: `0` nothing found, `3` only warnings, `4` findings, `1` usage or file error. Plain rendering exits 0 even with warnings.

Warnings and findings print rustc-style, the header starting with the kind (`warning`, `overlap`, `outside`, `text-overflow`, `hidden`); coloured only on a terminal, never with `NO_COLOR`. A normal render prints its warnings the same way on stderr. JSON: `{version, style, canvas:{w,h}, width_method, warnings:[{line,stmt,msg,kind,severity,column,end_column,source_line,label,help}], items:[{line,op,label,rect:[x1,y1,x2,y2],z,docked,overlay}], findings:[{kind,line,stmt,msg,other_line,column,end_column,source_line,label,help,severity}], summary:{findings,overlap,outside,text-overflow,hidden,warnings,items}}`. Details in [docs/wf-language.md](docs/wf-language.md#check-mode).

`wf validate` uses the same style as the image: the first valid name of a `-s` list, the file's own for `all`, and the config default otherwise.

## Configuration

An optional YAML file sets the default style. The built-in default is `clean`.

| Platform | Path |
|---|---|
| Linux, macOS | `~/.config/instant-wireframe/config.yaml` (or `$XDG_CONFIG_HOME/instant-wireframe/config.yaml`) |
| Windows | `%APPDATA%\instant-wireframe\config.yaml` |

```yaml
style: sketch
```

`style` is the only key. One style name, no `all`, no lists. Other lines (nesting, lists, unknown keys) and bad values give a warning on stderr and are ignored; a missing file is silent.

Precedence, highest first:

| # | Source |
|---|---|
| 1 | `-s` flag |
| 2 | `style` statement in the wireframe |
| 3 | config file |
| 4 | `clean` |

`--no-config` skips the file (for scripts and reproducible output). The browser build never reads it.

## Input format

One command per line or separated by `;`. `#` starts a comment at the start of a statement or when followed by a space or the end of the line; `#fff` and `Issue #42` are plain text. Boxes take `x1 y1 x2 y2`, points take `x y`.
Trailing `.flags` tune a shape. A backslash makes `; # " | *` and `\` plain text (`Issue \#42 \; done`), and `\.jpg` keeps a flag-like word in a label. Examples are in `examples/`.
The full language specification is in [docs/wf-language.md](docs/wf-language.md).

| Command | What |
|---|---|
| `phone` `tablet` `desktop` `laptop` `watch` `square`, `WxH`, `s W H` | canvas size |
| `g X Y` | grid units instead of pixels |
| `b` `i` `o` `av` `p` `l` `a` | box, image, ellipse, avatar, text lines, line, arrow |
| `t` `h` `n` | text, heading, note (point commands) |
| `btn` `in` `search` `chk` `radio` `tog` `slider` `prog` | controls |
| `list` `card` `video` `seg` `sel` `chip` `badge` `table` `chart` `ico` `side` | content widgets (coordinates required) |
| `nav` `tabs` `status` `kbd` | bars, docked when no coordinates are given |
| `modal` `sheet` `toast` | overlays, docked when no coordinates are given |
| `menu` `tip` | overlays with coordinates: dropdown panel (`-` divider) and tooltip (pointer at the bottom centre) |
| `dim` `blur` `z` | layering effects, `.zN` per item |

Flags: `.b` bold, `.c` centre, `.r` right, `.m` muted, `.f` strong fill, `.o` opaque surface fill, `.d` dashed, `.s` secondary button (ink outline, no fill), `.on` switched on, `.n` ink arrow, `.rN` radius, `.zN` layer.
Amounts are typed: `.N` text size (`t n h`), `.pN` percent (`slider prog`), `.nN` count (`list table chart`), e.g. `prog 10 10 300 20 .p70`.
Colours: `.red .green .blue .orange .gray` colour one item, each style has its own shades. No style adds colour by itself.
A flag a command does not use, or an unknown `.word` at the end of a label, gives a warning.

## Use with AI agents

`skills/wireframe/` is an agent skill that teaches a coding agent to write `wf` input, render it, and check the result. It has a short `SKILL.md` (the "check before you look" loop), a quick command table, a style guide and thirteen example files with images.

Add it to an agent by copying or symlinking the folder into the agent's skills directory:

```sh
ln -s "$PWD/skills/wireframe" ~/.claude/skills/wireframe     # Claude Code, all projects
cp -r skills/wireframe .claude/skills/                       # or per project
```

The agent needs `wf` on its PATH (see Build and install). `scripts/check-skill.sh` renders every example and every `wf` block in the skill, fails on warnings, and runs `wf validate` on every example file to fail on findings.

## Browser

Build with `scripts/build-web.sh`, then serve `web/` over HTTP. The default is the SVG build (small, all styles, no fonts needed).
PNG is a second WASM file that loads only when you ask for it.

```js
import { init, renderSvg, renderPng, preload, addFont, fontsFor } from './wf-loader.js';

await init({ base: '.' });                        // loads the SVG build
const { svg, width, height, warnings } =
  renderSvg('phone; nav Inbox', { style: 'sketch', seed: 7 });

// PNG on demand: loads the png wasm and the fonts the style needs
const bytes = await renderPng('phone; nav Inbox', { style: 'sketch', scale: 2 });  // Uint8Array
```

| Function | Does |
|---|---|
| `init({base})` | loads the SVG build from `base` |
| `renderSvg(src, {style, seed})` | returns `{svg, width, height, warnings}` |
| `renderPng(src, {style, scale, seed})` | returns `Promise<Uint8Array>`; loads the png build on first call and fetches missing fonts from `${base}/fonts/` in parallel |
| `preload({png, fonts})` | starts those downloads now, returns a promise |
| `addFont(name, bytes)` | use font bytes you already have (queued until the png build is up) |
| `fontsFor(style)` | font names a style needs |

The browser PNG build offers three fonts. Nothing is embedded; each is fetched when a style first needs it, or you pass your own bytes with `addFont`.

| Font name | Font | Styles |
|---|---|---|
| `sans` (plain) | Liberation Sans Regular and Bold | clean, dark, blocks, bold, spec |
| `patrick-hand` (hand-drawn) | Patrick Hand | sketch, drawn, notebook, whiteboard |
| `mono` | Share Tech Mono | blueprint, terminal, spec |

The `spec` style draws its text in the plain font (`sans`) and its rulers and size labels in `mono`, so it needs both.
In the browser, `drawn`, `notebook` and `whiteboard` PNGs use the hand-drawn font (the CLI keeps their own fonts).
`all` or `a,b` needs the union plus `sans` for captions.
```js
preload({ png: true, fonts: ['sans'] });          // warm up while the page loads
addFont('sans', myArrayBuffer);                   // or provide bytes yourself
```

## Playground

Editor on the left, live output on the right, running the real WASM build (no JavaScript renderer). Source in `web/playground/`; no framework, no bundler, no CDN.

```sh
scripts/build-playground.sh                          # builds the WASM and assembles dist/playground/
python3 -m http.server -d dist/playground 8080       # any static server; open http://localhost:8080
```

`dist/playground/` is a self-contained folder (git-ignored): it works from any static host and from a sub-path, but not from `file://` (browsers block WASM there). `--skip-wasm` reuses an earlier `scripts/build-web.sh`, `--out DIR` assembles elsewhere.

Style chips with thumbnails and an all-styles sheet, 21 examples (an always-visible strip plus a gallery, every one clean in all 11 styles: `node scripts/check-playground-examples.mjs`), warnings with line numbers (click to jump), zoom and fit, download SVG or PNG (the PNG build and fonts load on first use), copy `.wf`, share link (source in the URL hash, compressed), a searchable quick reference, light and dark theme. It remembers the last source and style in `localStorage` when the browser allows it (not in a sandboxed frame). A startup failure is printed on the page instead of leaving it blank.

**Live: https://ianwijma.github.io/instant-wireframe/** (GitHub Pages, branch `gh-pages`, path `/`).

Redeploy (builds, then force-pushes the site as the one commit of the orphan branch `gh-pages`):

```sh
scripts/deploy-pages.sh                # or --skip-wasm / --dir <built folder>
# one-time Pages setup:
gh api -X POST repos/ianwijma/instant-wireframe/pages -f 'source[branch]=gh-pages' -f 'source[path]=/'
```

Follow-up: a workflow that runs `scripts/build-playground.sh` and deploys on every push to `main` (needs the WASM toolchain in CI; not added here).

## Size and speed

Charts are drawn by `wf` itself from the measured data (`scripts/charts.mjs`).
Details: `docs/size-matrix.md`, `docs/speed.md`.
Measured on an AMD Ryzen 9 7945HX, 16 threads, Linux. Run `scripts/refresh-docs.sh` for current numbers.

<!-- numbers:start (generated by scripts/refresh-docs.sh from docs/size-matrix.json and docs/speed.json; do not edit) -->
Key numbers, as of 2026-12-13:

| What | Size (brotli) | Time |
|---|---|---|
| SVG build (wasm + js, 11 styles) | 66 kB | init 3.6 ms cold, first SVG 3.1 ms |
| PNG build (wasm + js, no fonts) | 654 kB | init 20.6 ms cold, first PNG 105.2 ms (clean) |
| Native `wf`, inbox.wf to PNG | 5.4 MB binary (raw) | 18.4 ms whole command |
<!-- numbers:end -->

Browser times are measured on localhost, so they leave out network time. The modelled bars in the second chart add it.

![Browser download size](docs/charts/browser-size.svg)

![Time to first PNG, clean](docs/charts/first-png-clean.svg)

![Time to first PNG, sketch](docs/charts/first-png-sketch.svg)

![Native CLI time](docs/charts/native-times.svg)

## Tests

The real `wf` binary runs on `tests/cases/**.wf`. Output is compared with `tests/expected/`.
- SVG: exact.
- PNG: per-channel tolerance 16, at most 0.2% differing pixels.
- Text: exit code + stderr + stdout.

```sh
cargo test -p wf-cli --test golden     # about 3 s
cargo test -p wf-cli --test coverage   # every feature has a case
WF_APPROVE=1 cargo test -p wf-cli --test golden   # approve new output
cargo run -p wf-testgen                # after editing crates/wf-testgen/src/tables.rs
```

`cargo test --workspace` runs both. On failure, open `target/golden-report/report.html`.

The golden suite runs in CI on every PR (`.github/workflows/spec-tests.yml`); a failed run uploads the report as an artifact.

Add a case: write `tests/cases/<layer>/<section>/<name>.wf`. Add a `cases.toml` entry only if not default. Approve.

| Layer | Meaning | Inputs | SVG | PNG | Text |
|---|---|---:|---:|---:|---:|
| a-rules | rules per spec section | 803 | 811 | 0 | 167 |
| b-styles | each command in 11 styles | 51 | 561 | 99 | 0 |
| c-pairs | flag pairs + colours | 310 | 460 | 50 | 0 |
| d-canvas | canvas and grid | 22 | 82 | 23 | 0 |
| e-screens | real screens, spec 10 recipes | 27 | 297 | 167 | 0 |
| f-cli | CLI, warnings, limits, exit codes | 104 | 48 | 13 | 64 |
| g-check | check mode | 30 | 0 | 1 | 30 |
| **Total** | 2873 checks | 1347 | 2259 | 353 | 261 |

Coverage fails when any of these has no case: command, (command, flag) pair, alias, preset, warning message, limit, CLI option, check finding, spec section. The lists come from the code: `wf_core::commands()`, `flags_for`, warning literals in source, limits consts, `wf -h`, check `Kind`.

Platforms:
- Same machine: every output is identical run to run (fixed seed 7, `--no-config`, bundled fonts).
- SVG: approved on Linux x86_64. Other platforms should match, since numbers are rounded, but `sin`/`atan2` from the system maths library may differ in rare last digits. Not guaranteed.
- PNG may differ slightly by rasteriser or CPU. The tolerance absorbs it.
- Expected files are about 15 MB (PNG about 7 MB). No Git LFS.

## Releasing

Actions, Release, Run workflow, on `main`. No changelog file, notes are generated on the release.

| Input | Values |
|---|---|
| `version_bump` | `patch`, `minor`, `major` |
| `release_type` | `prerelease` (`X.Y.Z-rc.N`), `release` |
| `dry_run` | default on: runs every job and keeps the archives, pushes no commit or tag, creates no release |

Always do a dry run first, also before the first release. The version starts at `0.0.1`, so the first release can be a patch, minor or major.
It tests, commits the new version, tags `vX.Y.Z`, builds every target and the browser bundle, and creates the GitHub release with `SHA256SUMS`.

One-time setup (owner):

| Where | What |
|---|---|
| Settings > Environments | create `release`, deployment branches: `main` only. No required reviewers (starting the run is the approval); add some for an approval step |
| Variable `RELEASE_ACTORS` | optional, logins allowed to run it. Default: the repository owner |
| Branch protection | if `main` blocks direct pushes, let GitHub Actions bypass it (the version job pushes the release commit) |

Local checks: `node --test scripts/release/*.test.mjs`, `bash scripts/release/test-install.sh`, `node scripts/next-version.mjs minor release`.

## Refresh the docs

`scripts/refresh-docs.sh` runs, in order: release build, `scripts/build-web.sh`, `scripts/size-matrix.sh`, `scripts/bench-speed.sh`, `scripts/charts.mjs`, `scripts/readme-table.mjs` (rewrites the key-numbers table between the `numbers:start` and `numbers:end` markers).
The charts skip cleanly if an input file is missing.
