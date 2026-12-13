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
cargo test -p wf-core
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
| `-s <style>` | one style, `a,b` for several, or `all` for a sheet |
| `-o <file>` | `.png` or `.svg`; `-` writes to stdout (default `wf.png`) |
| `-x <scale>` | pixel scale, `2` sharp, `0.5` small |
| `--seed <n>` | change the hand-drawn wobble |
| `--time` | print timings to stderr |
| `-h` | help |

Styles: clean, sketch, drawn, blueprint, dark, whiteboard, notebook, terminal, blocks, spec, bold.

## Input format

One command per line or separated by `;`. `#` starts a comment. Boxes take `x1 y1 x2 y2`, points take `x y`.
Trailing `.flags` tune a shape. Quote labels that need `;` or `#`. Examples are in `explore/examples/`.

| Command | What |
|---|---|
| `phone` `tablet` `desktop` `laptop` `watch` `square`, `WxH`, `s W H` | canvas size |
| `g X Y` | grid units instead of pixels |
| `b` `i` `o` `av` `p` `l` `a` | box, image, ellipse, avatar, text lines, line, arrow |
| `t` `h` `n` | text, heading, note (point commands) |
| `btn` `in` `search` `chk` `radio` `tog` `slider` `prog` | controls |
| `list` `card` `video` `seg` `sel` `chip` `badge` `table` `chart` `ico` `kbd` | content widgets |
| `nav` `tabs` `status` `side` | bars, docked when no coordinates are given |
| `modal` `sheet` `toast` | overlays |
| `dim` `blur` `z` | layering effects, `.zN` per item |

Flags: `.b` bold, `.c` centre, `.r` right, `.m` muted, `.f` filled, `.o` outlined, `.d` dashed, `.s` solid button, `.on`, `.n`, `.rN` radius, `.NUM` size or value.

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

In the browser, `drawn`, `notebook` and `whiteboard` PNGs use the hand-drawn font (the CLI keeps their own fonts).
`all` or `a,b` needs the union plus `sans` for captions. Fonts already embedded in a build are not fetched.

```js
preload({ png: true, fonts: ['sans'] });          // warm up while the page loads
addFont('sans', myArrayBuffer);                   // or provide bytes yourself
```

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
