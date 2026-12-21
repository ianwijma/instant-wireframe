---
name: wireframe
description: Draw wireframes, mockups, screen sketches, UI layout ideas and quick diagrams of screens (phone, tablet, desktop) as PNG or SVG from a few lines of text, using the `wf` CLI. Use when the user asks for a mockup, wireframe, screen layout, app or page sketch, onboarding or settings screen idea, or wants to see a UI before building it.
---

# Wireframes with `wf`

`wf` turns a short `.wf` text file into a PNG or SVG. One line per element, rectangles given by two corners.
Full language reference (source of truth): [docs/wf-language.md](../../docs/wf-language.md) in the instant-wireframe repository. This skill is the short version. Depth: [commands](references/commands.md), [styles](references/styles.md), [examples](references/examples.md).

## Rule 1: check before you look, keep images out of the conversation

Images and SVG text cost many tokens. A report line costs almost none.

1. Write the layout to a `.wf` file and edit that file with your edit tools. Do not paste long sources again.
2. Run `wf validate x.wf --no-config`. It prints findings and warnings as text. Fix them. Add `--json` when a script parses the report.
3. Render to a file: `wf -f x.wf -o x.png --no-config`. It prints one line: the absolute path.
4. Look at a PNG only when a visual check is really needed (first full render, big change, style choice). Use `-x 0.5`. If the user only wants the file, give the path and do not view it.
5. Never print image data (`-o -`) into the conversation. Never read an `.svg` back into context.

## The loop

```sh
wf validate x.wf --no-config              # findings + warnings, no image
wf validate x.wf --json --no-config       # same as one JSON object (for parsing)
wf validate x.wf --items --no-config      # also one line per item with its rectangle
wf -f x.wf -o x.png -x 0.5 --no-config    # small PNG, only when needed
wf -f x.wf -s sketch,dark -o cmp.png      # compare styles on one sheet
wf -f x.wf -o x.svg                       # vector file
```

`wf validate` reports four kinds of finding, each as a block that points at the line:

| Finding | Meaning | Usual fix |
|---|---|---|
| `overlap` | two boxes intersect and neither holds the other | move or resize; touching edges are fine |
| `outside` | an item leaves the canvas | pull it inside, or enlarge the canvas |
| `hidden` | a docked bar (`nav`, `tabs`, ...) covers part of an item | start content below `nav` (y 96), end above `tabs` (y 772) |
| `text-overflow` | a label is wider than its shape | shorten, widen the shape, or lower the size |

Exit codes (verified): plain render `0` always (warnings only go to stderr). With `wf validate`: `0` nothing found and no warnings, `3` warnings only, `4` findings. `1` for a usage or file error (missing file, `--json` without `validate`, `-o` with `validate`, bad `-x` value, unwritable output). Scripts and CI: pass `--no-config`.

Config: an optional `~/.config/instant-wireframe/config.yaml` can set a default `style:`. It changes output, so scripts and reproducible runs pass `--no-config`. A `style NAME` line in the file, or `-s`, wins over it.

Options: `-f FILE` (else text arguments, else stdin), `-s STYLE|a,b,c|all`, `-o OUT` (`.svg` = SVG, anything else PNG; default `wf.png`), `-x SCALE`, `--seed N`, `--no-config`, `wf validate [FILE] [--json] [--items]` (`validate` first, no `-o`).

No style adds colour by itself: only `.red .green .blue .orange` do. Styles whose base colours are not neutral: `terminal` (green ink), `blueprint` (blue paper), `whiteboard` (navy ink). `wf validate` also warns (exit 3) about characters the font cannot draw: no symbol or emoji font is bundled, so use plain text or shapes.

## Language in 12 lines

- **Size** first: `phone` (390x844, default), `tablet`, `desktop`, `laptop`, `watch`, `square`, `360x800`, `s 360 800`. The image adds 20 px padding.
- **Boxes**: `cmd x1 y1 x2 y2 label`. Two opposite corners, never width and height. All four numbers or none.
- **Text points**: `t x y text`, `h` heading, `n` note. `y` is the top of the line.
- **Flags** are trailing `.words`: `.o` outline fill, `.f` filled, `.d` dashed, `.s` secondary button, `.b` bold, `.m` muted, `.c` centre, `.r` right, `.on` checked, `.r8` radius, `.z3` layer.
- **Amounts have a letter**: `.14` is a text size only (`t n h b`). `.p60` is a percent (`slider`, `prog`). `.n5` is a count (`list`, `table`, `chart`, `menu`). A plain number on those warns.
- **Colour flags**: `.red .green .blue .orange .gray` on any box command and on `t n h`. Same shade rules in every style. Use them for error and status states, never as the only signal.
- **Parts**: `A | B | C` splits a label on `list seg side table nav tabs modal menu`. A part starting with `*` is active.
- **Docked** without numbers: `status` (44), `nav` (52), `tabs` (72 at bottom), `kbd`, `sheet`, `modal`, `toast`.
- **Paint order**: later lines cover earlier ones. `z N` or `.zN` changes the layer. Fills hide what is under them.
- **Escapes**: `;` ends a statement. `#` starts a comment at the start of a statement or before a space (`Issue #42` is text). Write `\;` `\#` `\"` `\|` `\*` to draw them. Quotes `"a; b"` protect `;` and `#` but end at the end of the line.
- **Dot-words in labels**: a last word like `.com` or `.5` is read as a flag and warns `unknown flag`. Write `\.com`.
- **Warnings**: unknown flags, styles, commands and out-of-range numbers warn on stderr with the line. Fix them all. Style names are lower case and take the raw rest of the line (`style dark`, not `style "dark"`).

Aliases: `box` b, `img` i, `text` t, `line` l, `arrow` a, `note` n, `input` in, `button` btn, `avatar` av, `toggle` tog, `check` chk, `para` p.

## Command quick reference

| Group | Commands |
|---|---|
| Canvas | `phone tablet desktop laptop watch square` `WxH` `s W H` `g X Y` `style NAME` |
| Include | `use parts/header.wf` splices another `.wf` file in (CLI only; path relative to the including file; any other extension is skipped with a warning). The part's canvas statements are ignored and its `z` stays inside it, so a part can keep its own preview canvas |
| Shapes | `b` box, `i` image, `video`, `o` ellipse, `av` avatar, `ico` icon (`ico 10 10 50 50 gear`: a name draws that icon, see commands.md), `l` line, `a` arrow (`.n` ink), `p` text lines |
| Text (point) | `t` text, `h` heading, `n` note (ink) |
| Controls | `btn in search sel chk radio tog slider prog seg chip badge` |
| Content | `list card table chart side` |
| Docked bars | `status nav tabs kbd` |
| Overlays | `modal sheet toast` `menu x1 y1 x2 y2 A \| *B \| - \| C` (dropdown, `-` divider) `tip x1 y1 x2 y2 Text` (tooltip, pointer at bottom centre: put it above its target) and `dim [percent]` `blur [radius]` |

Per command flags and arguments: [references/commands.md](references/commands.md).

## Fit text without measuring

Text is never measured, wrapped or clipped. `wf validate` finds `text-overflow` for you, but plan first:

- Text width is about **characters x 0.6 x size**, in every style. ALL CAPS and digits: 0.7. Keep 10 percent slack.
- Shape width = text width + 2 x padding. Padding 12 for `btn in sel list chip`, 6 for `badge`, 14 for a chat bubble.
- Default sizes: `b btn in sel chk list card` 14, `chip` 12, `badge` 11, `t` 15, `n` 12, `h` 24.
- Max characters at size 14 (12 px padding): width 100 gives 9, 160 gives 16, 200 gives 20, 280 gives 30, 358 gives 39. Table for sizes 12, 15 and 18: spec section 10.1.
- Long text: one `t` per line, 20 px apart for size 14. Centre a line in a box with `y = box centre - 7`.

## Safe content area (phone 390 x 844)

| Bars present | Content y range |
|---|---|
| `status` | 44 to 844 |
| `status`, `nav` | 96 to 844 |
| `status`, `nav`, `tabs` | 96 to 772 |
| `status`, `nav`, `kbd` | 96 to 584 |

Margins 16 (content x 16 to 374), or 24 for forms. Heights: `btn in sel` 44 to 48, `list` row 52 to 60, `seg` 32 to 40, `chip` 28 to 32, `tog` 28 to 44, `prog` 6 to 12. Spacing: 8 between related items, 16 between fields, 24 to 32 between groups. Step y by a fixed row height: compute, do not eyeball. Items that touch share an edge (`y2` of one is `y1` of the next). Two columns on a phone: 16 to 187 and 203 to 374.
Grid: `g 24 15` makes coordinates units of `W/24` by `H/15` px. Text sizes, amounts, radii and docked bars stay in px. Pick `GX = W / cell`: for 10 px cells `phone` is `g 39 84.4`, `desktop` `g 144 90`. Good for desktop layouts.

```wf
phone
status
nav Title | Back
# a row: avatar, two text lines, status badge, divider
av 16 112 60 156 AB
t 76 114 Primary line .b
t 76 136 Secondary line .m .13
badge 332 118 366 136 New .green
l 16 172 374 172
```

## Layering: dim, blur, modal, sheet, toast

`dim` and `blur` act on everything painted before them. Order the file: screen, `blur`, `dim`, overlay. Items for the inside of a `sheet` go after it.

```wf
phone
status
nav Photos | | Select
i 16 112 374 400 Photo
blur 3
dim 40
modal Delete photo? | This cannot be undone. | Cancel | *Delete
```

- `modal Title | Body | Button | *Primary`: centred dialog. Give a box (`modal 35 340 355 480 ...`) for a shorter one.
- `sheet Title`: bottom sheet from 55 percent of the height. Its content goes after it, about 40 px below its top.
- `toast Text`: write it after `tabs` and `kbd`.

## Error and status states

Dashed outline, colour, and a note. Colour alone is not enough.

```wf
phone
in 16 40 374 84 Email .red
b 12 36 378 88 .d .red
n 16 92 Enter a valid email address .12 .red
btn 16 130 374 174 Create account
chip 16 200 96 228 Paid .f .green
chip 106 200 186 228 Late .f .red
```

## Choosing a style

Default `clean`. `sketch` or `whiteboard` for early ideas, `blueprint` or `spec` for sizes, `dark` or `terminal` for dark UIs, `blocks` for layout only, `bold` for slides. Compare with `-s clean,sketch,dark` and look once. All eleven with an image: [references/styles.md](references/styles.md).

## Start from an example

Thirteen working files in [examples/](examples/) with images in [assets/](assets/), indexed in [references/examples.md](references/examples.md): login (with an error state), list, detail, settings, dashboard, modal over blur, sheet, onboarding, empty state, table, tablet split, a gallery of every widget and a style demo. Copy the closest one and change it. They all pass `wf validate` with no findings.

## Common mistakes

| Mistake | Fix |
|---|---|
| `btn 16 700 358 48` (width and height) | `btn 16 700 374 748`: `x2 y2` are absolute |
| `slider ... .60`, `chart ... .12`, `table ... .5` | `.p60`, `.n12`, `.n5` |
| Looking at the PNG after every edit | `wf validate` first, view only for a visual question |
| Printing the SVG or `-o -` into the chat | write `-o file.png`, give the path |
| Coordinates on `nav` or `tabs` while also docking | write `nav Title`, `tabs *A \| B` without numbers |
| `dim` or `blur` after the modal | they only affect earlier lines |
| `;` or `#` followed by a space in a label | escape (`\;`, `\#`) or quote the label |
| Label ending in `.com` or `.5` | write `\.com`, `\.5` |
| Long text in a narrow box | no wrapping: shorten, or one `t` per line |
| Ignoring `warning:` or exit code 3 or 4 | each one is a dropped or misplaced element |
| `style "dark"`, `style Dark` | `style dark` (lower case, no quotes) |
| `chart` and `table` as real data | placeholders with random bars: label real data with `t` |

## If `wf` is missing

Run `command -v wf`. If absent, see the repository README, section "Build and install": `cargo build --release -p wf-cli` (binary `target/release/wf`) or `cargo install --path crates/wf-cli`. Then use that path.
