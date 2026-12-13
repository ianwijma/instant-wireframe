---
name: wireframe
description: Draw wireframes, mockups, screen sketches, UI layout ideas and quick diagrams of screens (phone, tablet, desktop) as PNG or SVG from a few lines of text, using the `wf` CLI. Use when the user asks for a mockup, wireframe, screen layout, app or page sketch, onboarding or settings screen idea, or wants to see a UI before building it.
---

# Wireframes with `wf`

`wf` turns a short text description into a PNG or SVG. One line per element, rectangles given by two corners.
Reference: [commands](references/commands.md), [styles](references/styles.md), [examples](references/examples.md).

## Rule 1: keep output out of the conversation

SVG text and images cost many tokens. A file path costs almost none.

1. Always write to a file: `-o <file>.png`. Never print image data (`-o -`) into the conversation. Use `-o -` only when piping into another program or a file.
2. Put the source in a `.wf` file and render with `-f`. Edit that file with your edit tools. Do not paste long sources again. One-liners as an argument are fine.
3. Never read an `.svg` back into context.
4. Look at the PNG only when a visual check is needed: the first render and after a layout change. Use `-x 0.5` for the check. If the user only wants the file, give the path and do not view it.
5. Cheap check first: stderr warnings. On success `wf` prints one line, the absolute path of the file it wrote.

## Run it

```sh
wf -f login.wf -o login.png -x 0.5          # normal loop: file in, small PNG out
wf "phone; nav Inbox; btn 16 700 374 748 Send" -o inbox.png   # short text as an argument
cat login.wf | wf -s dark -o login-dark.png # stdin
wf -f login.wf -s sketch,dark,bold -o cmp.png   # several styles side by side
wf -f login.wf -s all -o all.png            # every style, one sheet
wf -f login.wf -o login.svg                 # vector file (-x is ignored for svg)
```

| Flag | Meaning |
|---|---|
| `-f <file>` | source file. Otherwise the arguments are joined as the source, otherwise stdin is read |
| `-s <style>` | one style, `a,b,c` for a comparison sheet, or `all`. Default `clean` |
| `-o <file>` | `.png` or `.svg` by extension (anything else is PNG). Default `wf.png` in the current folder. `-` = stdout |
| `-x <n>` | pixel scale. `1` is default, `2` sharp, `0.5` small and fast |
| `--seed <n>` | other hand-drawn wobble (sketch, drawn, notebook, whiteboard) |
| `--time` | timings on stderr |

Exit code: `0` on success **even with warnings** (they only go to stderr). `1` for a missing file, bad flag value or unwritable output. An unknown `-s` name silently falls back to `clean`.
A file can set its own default with a `style sketch` line; `-s` overrides it.

## Mental model

- **Screen size**: first line, `phone` (390x844), `tablet` (820x1180), `desktop` (1440x900), `laptop` (1280x800), `watch`, `square`, `360x800` or `s 360 800`. Default phone. The image has 20 px extra border.
- **Coordinates**: pixels, origin top-left, y grows downward. Boxes are `x1 y1 x2 y2` (two opposite corners, not width and height). Text commands `t h n` take a point `x y`, where y is the top of the line.
- **Grid units**: `g 24 15` makes the screen 24 columns by 15 rows, and all coordinates become grid units (decimals allowed). Text sizes and docked bars stay in pixels. Good for desktop layouts.
- **Flags** are trailing words with a dot: `.o` outlined, `.f` filled, `.d` dashed, `.s` secondary button, `.b` bold, `.m` muted, `.c` centred, `.r` right-aligned, `.on` checked, `.r8` radius, `.z3` layer, `.60` a number (size, percent or count). Unknown flags are ignored silently.
- **Parts**: `A | B | C` splits a label into tabs, rows or buttons. `*A` marks the active part: `tabs *Home|Search|Me`.
- **Docked**: `status`, `nav`, `tabs`, `kbd`, `sheet`, `modal`, `toast` need no coordinates when written without numbers. `status` and `nav` stack at the top (44 + 52 px, content starts at y 96). `tabs` sit at the bottom (72 px, content ends at y 772 on a phone).
- **Paint order**: later lines paint over earlier ones. `.zN` or `z N` changes the layer.
- **Quotes**: a label with `;` or `#` needs quotes: `t 16 20 "Order #12; paid"`.

## Command quick reference

Details, flags and examples: [references/commands.md](references/commands.md).

| Group | Commands |
|---|---|
| Canvas | `phone tablet desktop laptop watch square` `WxH` `s W H` `g X Y` `style NAME` |
| Shapes | `b` box, `i` image, `video`, `o` ellipse, `av` avatar, `ico` icon, `l` line, `a` arrow, `p` text lines |
| Text (point) | `t` text, `h` heading, `n` note (accent colour) |
| Controls | `btn in search sel chk radio tog slider prog seg chip badge` |
| Content | `list card table chart side` |
| Docked bars | `status nav tabs kbd` |
| Overlays | `modal sheet toast` |
| Layering | `dim [percent]` `blur [radius]` `z N` and `.zN` |

## Working loop

1. Pick the size and write `screen.wf`: canvas line, docked bars, then content top to bottom. Start from a close match in [examples](references/examples.md).
2. Render small: `wf -f screen.wf -o screen.png -x 0.5`. Read stderr. A line `warning: ...` means a command was dropped (unknown name, too few numbers). Fix it before looking.
3. View `screen.png` once. Check: overlap, text running out of its box, things outside the frame, empty gaps.
4. If positions are off, render the `spec` style at full scale: `wf -f screen.wf -s spec -o spec.png`. Every box shows `x,y WxH` and rulers mark every 50 px. Fix the numbers in the file. `spec` labels only boxes that have four coordinates.
5. Edit the file, render again. Repeat from 2. Do not view after tiny edits.
6. Final: render at `-x 1` or `-x 2` in the style the user wants and give the path.

Text is not measured or wrapped. About 7.5 px per character at 15 px, 6.5 at 13 px. Hand-drawn styles are about 15 percent wider. Leave 20 percent slack, or shorten the label.

## Layout recipes

| Thing | Value |
|---|---|
| Phone side margin | 16 (content x 16 to 374), or 24 for forms (24 to 366) |
| Two columns on a phone | 16 to 187 and 203 to 374 (gap 16) |
| Three columns on a phone | 16 to 122, 142 to 248, 268 to 374 |
| Tap targets | buttons and inputs 44 to 52 tall, list rows 56 to 72 |
| Spacing | 8 between related items, 16 between fields, 24 to 32 between groups |
| Text lines | 15 px text needs 22 to 26 px per line; a title plus subtitle = 22 + 22 |
| Section label | `t 16 y TITLE .m .12` then content 24 px lower |
| Phone free area | y 96 to 772 with `status`, `nav` and `tabs`; y 44 to 844 with only `status` |
| Desktop | sidebar `side 0 0 240 900`, content from x 272 to 1408, gutter 32 |
| Other sizes | `360x800` Android, `430x932` large phone, `1024x768` small tablet, `1920x1080` wide desktop |

Avoid overlap: pick row height first, then step y by that height (`y, y+H, y+2H`). Put the text inside its box with at least 12 px side padding. Items that should touch share an edge (`y2` of one is `y1` of the next). Compute coordinates, do not eyeball them.
Rows with several parts: place `av` at x 16, text at x 76 (avatar 44 wide plus 16), right-aligned items with `.r` at x 374.

```wf
phone
status
nav Title | Back
# a card row: avatar, two text lines, badge, divider
av 16 112 60 156 AB
t 76 114 Primary line .b
t 76 136 Secondary line .m .13
badge 336 118 366 136 2
l 16 172 374 172
```

## Layering: dim, blur, modal, sheet, toast

`dim` and `blur` act on everything painted before them. Order the file: screen, `blur`, `dim`, overlay.

```wf
phone
status
nav Photos | | Select
i 16 112 374 400 Photo
blur 3
dim 40
modal Delete photo? | This cannot be undone. | Cancel | *Delete
```

- `blur N`: blur radius (default 4). `dim N`: black layer at N percent (default 45 to 60).
- `modal Title | Body | Button | *Primary`: centred dialog, any number of buttons. Pass a box (`modal 35 340 355 480 ...`) for a shorter dialog.
- `sheet Title`: bottom sheet from 55 percent of the height. Draw its content after it in the file, y from about 40 px below the sheet top.
- `toast Text`: dark pill above the lowest docked bar. Write it after `tabs` and `kbd`, or `kbd` covers it.
- `z 5` or `.z5` pulls an item above lines written later: `btn 16 700 374 748 Pay .z5`.

## Choosing a style

Default `clean` for specs and handoff. `sketch`/`whiteboard` for early ideas ("this is not final"), `blueprint`/`spec` for sizes, `dark`/`terminal` for dark UIs, `blocks` for layout only, `bold` for slides. Compare: `-s clean,sketch,dark`. All eleven with an image: [references/styles.md](references/styles.md).

## Common mistakes

| Mistake | Fix |
|---|---|
| Width and height instead of corners: `btn 16 700 358 48` | `btn 16 700 374 748`: x2 and y2 are absolute |
| Printing the SVG or `-o -` into the chat | write `-o file.png`, give the path |
| Viewing a PNG after every edit | check stderr first, view after layout changes, `-x 0.5` |
| Forgetting a size line, getting a phone | write `desktop`, `tablet`, `1280x720` first |
| Coordinates for docked bars | write `nav Title`, `tabs *A|B` with no numbers, start content at y 96 |
| `side` or `list` with no box | they need four coordinates (`side` warns, `list` too) |
| `dim` or `blur` after the modal | they only affect earlier lines. Modal goes last |
| `;` or `#` in a label | quote it: `"Order #12"` |
| Label ending in `.com` or `.5` | the last word is read as a flag. Reword |
| Long text in a narrow box | no wrapping. Shorten, or stack `t` lines 24 px apart |
| Ignoring a `warning:` line | the command was dropped. Exit code is still 0, so read stderr |
| Typo in `-s` name | silently renders `clean`. Names: clean sketch drawn blueprint dark whiteboard notebook terminal blocks spec bold |
| Trusting `chart` or `table` data | they are placeholders with random bars. Label real data with `t` |

## If `wf` is missing

Check `command -v wf`. If absent, use the repository's README section "Build and install": `cargo build --release -p wf-cli` (binary `target/release/wf`) or `cargo install --path crates/wf-cli`. If the README names a release or install script, prefer that. Then run the commands above with that path.
