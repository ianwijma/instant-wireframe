# Decisions

Append only. Confirmed by the user.

| # | Decision | Written into |
|---|---|---|
| 1 | The real tool is written in Rust: one core library, a CLI binary and a WASM build for the browser. | this file |
| 2 | The CLI ships everything: SVG and PNG output, all styles, all fonts embedded. Its size is not a concern. | this file |
| 3 | Custom themes are dropped for now. Only the built-in styles exist. | this file |
| 4 | The input format is the one from the prototype in `explore/`: corner coordinates, optional grid units, dot flags, paint-order layering with `dim`, `blur`, `z` and `.zN`. | this file |
| 5 | The browser build's size is the main concern. What it includes (PNG, which styles, which fonts) is decided after the size matrix is measured. | this file |
| 6 | Browser default is SVG only. PNG is a separate WASM file loaded on demand. | docs/size-matrix.md (data) |
| 7 | Every browser build includes all 11 styles. | docs/size-matrix.md (data) |
| 8 | The browser renderer is the Rust WASM build only. No separate JavaScript renderer. | this file |
| 9 | The README shows current size and speed numbers, and its graphs are drawn by the tool itself. | README.md |
| 10 | Browser fonts are never embedded. A font is fetched when a style first needs it; the loader also offers a preload call and accepts font bytes from the page. | web/wf-loader.js, README.md |
| 11 | The browser PNG build offers three fonts: plain, hand-drawn, mono. All 11 styles map onto these. The CLI keeps every font (decision 2). | web/wf-loader.js, README.md |
| 12 | The project lives in a public GitHub repository. The tool work goes straight to main; the release setup comes as one separate PR. | git history |
| 13 | Releases follow the pr-reviewer pattern: started by hand with a major/minor/patch choice, tag `vX.Y.Z`, tar.gz per target with checksums on a GitHub release, plus an install script. The installable CLI comes first. | .github/workflows/release.yml |
| 14 | The browser build is attached to the GitHub release as a bundle. npm publishing is wanted later, not now. | .github/workflows/release.yml |
| 15 | The default style is `clean`. A config file at `~/.config/instant-wireframe/config.yaml` (YAML, honours `$XDG_CONFIG_HOME`; `%APPDATA%\instant-wireframe\config.yaml` on Windows) can set another default with `style: <name>`. CLI only; `--no-config` ignores it. | README.md, crates/wf-cli/src/config.rs |
| 16 | Hard limits on sizes and counts. A value over the limit is clamped and gives a warning that names the value entered and the value used. Infinite and control-character input is handled the same way, never passed through. | docs/wf-language.md |
| 17 | Characters with a meaning in the language (`#`, `"`, `;`, `|`, `*`, a trailing `.flag`) can be escaped with a backslash and are then drawn as plain text. `#` stays the comment character. | docs/wf-language.md |
| 18 | Nothing is dropped silently: unknown flags and unknown styles always warn. One to three numbers on a docking command warns and still draws. | docs/wf-language.md |
| 19 | Amounts are typed: `.pN` is a percentage (slider, progress), `.nN` is a count (rows, bars). A plain `.N` only means text size. Zero is a real zero. | docs/wf-language.md |
| 20 | A small fixed set of colour flags (`.red .green .blue .orange .gray`) works in every style; each style picks its own shade. A style changes how things look, never what is supported. | docs/wf-language.md |
| 21 | Hand-drawn wobble is seeded per item, so adding an item does not change the others. | docs/wf-language.md |
| 22 | Docked bars keep following the explicit layer order. | docs/wf-language.md |
| 23 | A check mode (`wf --check --json`) reports warnings, overlaps, items outside the frame and text that will not fit. It comes as its own PR. | README.md |
| 24 | `#` starts a comment only at the start of a statement or when followed by a space or the end of the line. `Issue #42` and `#fff` are plain text. `\#` also works. | docs/wf-language.md |
| 25 | No licence file for now. | (none) |
| 26 | Only needed PRs stay open; superseded ones are closed. The owner reviews and merges the open PRs. | GitHub |
| 27 | After the release setup is merged: one dry-run release, then the first real release 0.1.0. | GitHub |
| 28 | The JavaScript prototype (`explore/`) is deleted. A proper playground (editor left, output right) is built on the real browser build. | web/ |
| 29 | A large test suite runs the real CLI against `.wf` files and compares SVG output and PNG images (visual regression), covering the whole spec across styles. The number of tests is reported to the owner before it is built. | (pending) |
| 30 | Replaces decision 4: the input format is the one in docs/wf-language.md, no longer the prototype's. | docs/wf-language.md |
| 31 | Test suite size: the recommended plan, about 1,700 tests (686 input files, about 1,270 SVG and 300 image comparisons, 145 text checks). SVG exact match is the main check; images use bundled fonts, a fixed seed and a small tolerance. | tests/ |
| 32 | Overlap check: an item on a higher layer (`.zN` / `z`) drawn over an item on a lower layer is intended and is never an `overlap` finding. No new flag. | docs/wf-language.md, crates/wf-core/src/check.rs |
| 33 | Characters the style's font cannot draw give a `--check` warning per item. No symbol font is bundled. | docs/wf-language.md, skills/wireframe/SKILL.md, crates/wf-core/src/check.rs, crates/wf-core/src/png.rs |
| 34 | Reuse between files is include only: a `use FILE` statement pulls in another `.wf` file. No named blocks, parameters or variables for now. | docs/wf-language.md, skills/wireframe/references/commands.md, crates/wf-core/src/parser.rs, crates/wf-cli/src/main.rs |
| 35 | `ico` takes a name from a set of 24: gear, home, user, plus, search, bell, menu, close, check, more, chevron, arrow, folder, file, trash, edit, star, heart, mail, calendar, lock, download, link, info. An unknown name keeps the old shape and gives a warning. | docs/wf-language.md, skills/wireframe/references/commands.md, crates/wf-core/src/icons.rs, crates/wf-core/src/render.rs |
| 36 | No collapsed (icons only) sidebar. It is too specific to one design. Features are added only when they are general, not to fit a single wireframe job. | this file |
| 37 | Usage-feedback work ships as two PRs. Round 1: glyph warning, overlap by layer, text size on `b` labels, a `list` flag to hide the chevron, `bold` hint in the skill. Round 2: `use`, named icons, `menu` and `tip` widgets. First release after round 1 is merged, then the skill goes into Skillshare. | Round 1 (branch wf-round-1): docs/wf-language.md, skills/wireframe/SKILL.md, skills/wireframe/references/commands.md, crates/wf-core/src/check.rs, crates/wf-core/src/png.rs, crates/wf-core/src/parser.rs, crates/wf-core/src/render.rs. Round 2 (branch wf-round-2): docs/wf-language.md, skills/wireframe/SKILL.md, skills/wireframe/references/commands.md, crates/wf-core/src/parser.rs, crates/wf-core/src/icons.rs, crates/wf-core/src/render.rs, crates/wf-core/src/layout.rs, crates/wf-cli/src/main.rs |
| 38 | No automatic accent colour. In every style an element is drawn in the style's base colours unless it carries an explicit colour flag (`.red`, `.green`, `.blue`, `.orange`). Primary buttons, selected (`*`) items and the like are shown without colour, the way the `bold` style does it. Ships as a third PR. | docs/wf-language.md, skills/wireframe/SKILL.md, skills/wireframe/references/commands.md, skills/wireframe/references/styles.md, README.md, web/playground/reference.js, crates/wf-core/src/style.rs, crates/wf-core/src/render.rs, crates/wf-core/tests/no_accent.rs |
| 39 | `use` only includes `.wf` files. Any other path is skipped with a warning and is not read. Reason: a future renderer or viewer can then treat every included file as a `.wf` file and render it without further checks. | crates/wf-core/src/parser.rs, crates/wf-core/tests/use_include.rs, crates/wf-cli/tests/common/mod.rs, docs/wf-language.md, skills/wireframe/SKILL.md, skills/wireframe/references/commands.md, web/playground/reference.js, tests/cases (use fixtures renamed to `*.part.wf`), tests/expected |
| 40 | A root `package.json` named `@ianwijma/instant-wireframe`, `"private": true`, makes IW linkable as a local package. Exports: `./svg`, `./png` (web/pkg, types from wasm-bindgen), `./loader` (web/wf-loader.js), `./fonts/*`. Built output stays out of git: run `pnpm run build` once, then link. `files` is set so a later CI-built npm tarball ships the build. Not published yet. | package.json |
| 41 | Parse problems become rustc-style diagnostics: message, file, line, column, end column, source line, caret label, optional help. They stay warnings; the file still draws. No codes. Hand-written formatter, no new crate (annotate-snippets is the fallback). WASM: new `check(src)` returning `{ diagnostics, formatted }`, plus a `diagnostics` array next to `warnings` in render results. CLI `--check` prints the formatted form, coloured on a terminal (off for pipes and `NO_COLOR`); `--json` carries the fields. | crates/wf-core/src/parser.rs, crates/wf-core/src/diagnostic.rs, crates/wf-wasm/src/lib.rs, crates/wf-cli/src/main.rs |
| 42 | A normal render always prints the full rustc-style warnings to stderr (coloured on a terminal), not one-liners. The image is still written. | crates/wf-cli/src/main.rs |
| 43 | `wf validate <file.wf>` does what `--check` did: parse warnings plus layout findings, no image, exit 0/3/4/1, with `--json` and `--items`. | crates/wf-cli/src/main.rs, README.md, skills/wireframe |
| 44 | The `--check` flag is removed; `wf validate` replaces it. Syntax problems still show on a normal render (decision 42). | crates/wf-cli/src/main.rs, README.md, skills/wireframe |
| 45 | Layout findings (overlap, outside, text-overflow, hidden) use the same rustc-style block, pointing at the item's line. | crates/wf-core/src/check.rs, crates/wf-core/src/diagnostic.rs |
