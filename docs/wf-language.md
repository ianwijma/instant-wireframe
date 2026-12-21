# The `.wf` language

Specification of the `.wf` wireframe language, as implemented by `wf` 0.1.0.

- Reader: a language model that gets this file as context and must write a correct wireframe on the first try. Humans come second.
- Source of truth: `crates/wf-core/src/{parser,limits,render,style}.rs` and `crates/wf-cli/src/main.rs`.
- Every `wf` example below is rendered by `scripts/check-spec.sh`. Blocks tagged `wf` must render with no warning. Blocks tagged `wf warn` must print at least one warning.
- **Rule** marks a statement the implementation follows exactly. "Silently" means: no warning, exit code 0.
- Nothing is dropped silently: a flag, style or number that has no effect or is out of range gives a warning ([11](#11-warnings-and-exit-codes)). The few silent cases are listed in [11.2](#112-accepted-silently).
- Pixels are canvas pixels (1 unit = 1 px unless a grid is set, see [4.3](#43-grid-units)).

Contents

1. [Overview and cheat sheet](#1-overview-and-cheat-sheet)
2. [Glossary](#2-glossary)
3. [Rules that bite](#3-rules-that-bite)
4. [Canvas](#4-canvas)
5. [Coordinates and docking](#5-coordinates-and-docking)
6. [Labels, parts, flags](#6-labels-parts-flags)
7. [Styles](#7-styles)
8. [Layering](#8-layering)
9. [Commands A-Z](#9-commands-a-z)
10. [Recipes](#10-recipes)
11. [Warnings and exit codes](#11-warnings-and-exit-codes)
12. [Appendix](#12-appendix): [grammar](#121-grammar), [CLI](#122-cli), [determinism and seed](#123-determinism-and-seed), [quirks](#124-quirks), [what the language cannot do](#125-what-the-language-cannot-do), [version](#126-version)

---

## 1. Overview and cheat sheet

A `.wf` file is a list of statements. Each statement draws one thing (a button, a line of text) or sets a canvas option (size, grid, style, layer). Output is an SVG or PNG wireframe.

### 1.1 Example

```wf
phone
status
nav Inbox | Back | Edit
search 16 108 374 144 Find a message
list 16 160 374 340 Ana | *Ben | Cleo
btn 16 360 374 404 Compose
chip 16 420 90 448 Unread .f
tog 16 468 374 498 *Notifications
tabs Mail | *Chat | Me
```

![Rendering of the overview example](img/wf-language-overview.png)

```sh
wf -f screen.wf -o screen.png          # PNG
wf -f screen.wf -s sketch -o screen.svg # SVG, hand-drawn style
```

The CLI is described in [12.2](#122-cli).

### 1.2 Cheat sheet

Columns: `cmd` is the command (aliases in the entry). `args` is the numbers it reads. `parts?` says whether `|` splits the label ([6.4](#64-parts-and-the-active-marker)). `docks?` says whether the command works without coordinates ([5.3](#53-docking)). Every command that creates an item also honours the layer flag `.zN` ([8.1](#81-paint-order)). Every box and point command also honours the five colour flags `.red .green .blue .orange .gray` ([6.9](#69-colour-flags)). Neither is repeated in the table. A flag that a command does not honour warns ([6.5](#65-trailing-flags)). Click a command for its entry.

| cmd | args | parts? | flags honoured | docks? | one-line example |
|---|---|---|---|---|---|
| [`a`](#a) | x1 y1 x2 y2 | no | `.d .n` | no | `a 10 10 200 80 .n` |
| [`av`](#av) | x1 y1 x2 y2 | no | none | no | `av 10 10 50 50 AB` |
| [`b`](#b) | x1 y1 x2 y2 | no | `.f .o .d .rN .N` | no | `b 10 10 200 80 Card .f` |
| [`badge`](#badge) | x1 y1 x2 y2 | no | none | no | `badge 10 10 40 28 12` |
| [`blur`](#blur) | [radius] | no | none | no | `blur 6` |
| [`btn`](#btn) | x1 y1 x2 y2 | no | `.s .rN` | no | `btn 16 700 374 744 Send` |
| [`card`](#card) | x1 y1 x2 y2 | no | `.rN` | no | `card 10 10 190 160 Trip` |
| [`chart`](#chart) | x1 y1 x2 y2 | no | `.nN` | no | `chart 10 10 190 120 .n5` |
| [`chip`](#chip) | x1 y1 x2 y2 | no | `.f` | no | `chip 10 10 80 38 Tag .f` |
| [`chk`](#chk) | x1 y1 x2 y2 | `*` only | `.on` | no | `chk 10 10 200 40 *Remember` |
| [`dim`](#dim) | [percent] | no | none | no | `dim 40` |
| [`g`](#g) | gx gy | no | none | no | `g 39 84.4` |
| [`h`](#h) | x y | no | `.c .r .m .N` | no | `h 20 20 Title` |
| [`i`](#i) | x1 y1 x2 y2 | no | `.f .o .d .rN` | no | `i 10 10 200 120 Photo` |
| [`ico`](#ico) | x1 y1 x2 y2 | no | none | no | `ico 10 10 50 50` |
| [`in`](#in) | x1 y1 x2 y2 | no | `.rN` | no | `in 10 10 300 54 Email` |
| [`kbd`](#kbd) | [x1 y1 x2 y2] | no | none | yes, bottom 260 | `kbd` |
| [`l`](#l) | x1 y1 x2 y2 | no | `.d` | no | `l 10 10 200 10 .d` |
| [`list`](#list) | x1 y1 x2 y2 | yes | `.nN .x` | no | `list 10 10 300 230 A \| *B \| C` |
| [`menu`](#menu) | x1 y1 x2 y2 | yes | `.rN .nN` | no | `menu 10 60 160 160 Profile \| *Settings \| - \| Sign out` |
| [`modal`](#modal) | [x1 y1 x2 y2] | yes | `.rN` | yes, centred | `modal Title \| Body \| Cancel \| OK` |
| [`n`](#n) | x y | no | `.b .c .r .N` | no | `n 20 20 A note` |
| [`nav`](#nav) | [x1 y1 x2 y2] | yes | none | yes, top 52 | `nav Title \| Back \| Edit` |
| [`o`](#o) | x1 y1 x2 y2 | no | `.f` | no | `o 10 10 60 60 Ring .f` |
| [`p`](#p) | x1 y1 x2 y2 | no | none | no | `p 10 10 200 80` |
| [`phone` and other presets](#presets) | none | no | none | no | `desktop` |
| [`prog`](#prog) | x1 y1 x2 y2 | no | `.pN` | no | `prog 10 10 300 20 .p70` |
| [`radio`](#radio) | x1 y1 x2 y2 | `*` only | `.on` | no | `radio 10 10 200 40 Option .on` |
| [`s`](#s) | w h | no | none | no | `s 400 300` |
| [`search`](#search) | x1 y1 x2 y2 | no | none | no | `search 10 10 300 50` |
| [`seg`](#seg) | x1 y1 x2 y2 | yes | `.rN` | no | `seg 10 10 300 44 Day \| *Week` |
| [`sel`](#sel) | x1 y1 x2 y2 | no | `.rN` | no | `sel 10 10 200 50 Country` |
| [`sheet`](#sheet) | [x1 y1 x2 y2] | no | `.rN` | yes, bottom 45% | `sheet Share` |
| [`side`](#side) | x1 y1 x2 y2 | yes | none | no | `side 0 0 200 300 Home \| *Reports` |
| [`slider`](#slider) | x1 y1 x2 y2 | no | `.pN` | no | `slider 10 10 300 30 .p30` |
| [`status`](#status) | [x1 y1 x2 y2] | no | none | yes, top 44 | `status 10:30` |
| [`style`](#style) | name | no | none | no | `style sketch` |
| [`t`](#t) | x y | no | `.b .c .r .m .N` | no | `t 20 20 Hello .b` |
| [`table`](#table) | x1 y1 x2 y2 | yes | `.nN` | no | `table 10 10 300 200 A \| B .n3` |
| [`tabs`](#tabs) | [x1 y1 x2 y2] | yes | none | yes, bottom 72 | `tabs Home \| *Search \| Me` |
| [`tip`](#tip) | x1 y1 x2 y2 | no | none | no | `tip 40 10 160 50 Save your work` |
| [`toast`](#toast) | [x1 y1 x2 y2] | no | none | yes, above bottom | `toast Saved` |
| [`tog`](#tog) | x1 y1 x2 y2 | `*` only | `.on` | no | `tog 10 10 300 40 Alerts .on` |
| [`use`](#use) | path | no | none | no | `use parts/header.wf` |
| [`video`](#video) | x1 y1 x2 y2 | no | `.f .o .d .rN` | no | `video 10 10 200 120` |
| [`WxH`](#wxh) | none | no | none | no | `400x300` |
| [`z`](#z) | [layer] | no | none | no | `z 1` |

---

## 2. Glossary

One term per concept. This document uses these words and no others for these things.

| Term | Meaning |
|---|---|
| statement | One command with its arguments. Ends at a newline or `;` ([6.1](#61-statements-and-comments)) |
| command | The first word of a statement: `btn`, `t`, `g`, `phone`, `400x300`. Aliases are other names for a command ([6.2](#62-command-names-aliases-and-numbers)) |
| box command | A command that takes the four numbers `x1 y1 x2 y2` (a rectangle). 35 commands are box commands ([5.1](#51-box-and-point-commands)) |
| point command | `t`, `n`, `h`: they take two numbers `x y` |
| setting command | `g s z style dim blur`, the presets and `WxH`. They set state or draw a full-canvas layer |
| include | `use PATH`: splices another file in at that point ([6.10](#610-includes-use)) |
| rectangle | The area given by `x1 y1 x2 y2` of a box command |
| `b` command | The plain rectangle command `b` (alias `box`). The word "box" alone is not used for it |
| label | The text of a statement: what is left after the numbers and the trailing flags are removed ([6.3](#63-quotes-and-the-label)) |
| parts | The pieces of a label split at `\|` ([6.4](#64-parts-and-the-active-marker)) |
| active part | A part that starts with `*` |
| flag | A trailing word `.word`, `.5`, `.r8`, `.p50`, `.n4` or `.z2` that the command knows ([6.5](#65-trailing-flags)). Kinds: named flag, size flag `.N`, percent flag `.pN`, count flag `.nN`, radius flag `.rN`, layer flag `.zN`, colour flag |
| colour flag | One of `.red .green .blue .orange .gray`: draws one item in that colour ([6.9](#69-colour-flags)) |
| escape | A backslash before one of `# " ; \| * \\` or before a flag-shaped word: the character or word is drawn as plain text ([6.1](#61-statements-and-comments)) |
| canvas | The drawing area, W x H px, origin top-left ([4](#4-canvas)) |
| image | The output file: the canvas plus padding on all sides |
| frame | The rounded outline the style draws around the canvas ([4.2](#42-padding-frame-and-clipping)) |
| docked | A box command written without coordinates that takes a default rectangle ([5.3](#53-docking)) |
| paint order | Items sorted by layer, then by source order ([8.1](#81-paint-order)). Later items cover earlier ones |
| item | One drawn result of a statement (statements that only set state create no item) |
| opaque | An item whose fill hides what is under it ([8.2](#82-opaque-and-transparent-components)) |
| style | A named look: `clean`, `sketch`, ... ([7](#7-styles)) |
| colour roles | The style colours: background, surface, ink, strong, muted, accent, button text ([7.1](#71-colour-roles)) |
| font factor | The style's text size multiplier. Drawn size = nominal size x font factor ([7.2](#72-stroke-font-radius-and-extras)) |
| nominal size | A text size as written in this document or in a `.N` flag, before the font factor |
| shade | The colour a style uses for one colour flag ([7.1](#71-colour-roles)) |

---

## 3. Rules that bite

1. **`;` ends a statement, and a `#` followed by a space starts a comment.** Write a backslash before the character to draw it: `\;`, `\#`, `\"`, `\|`, `\*`, `\\`.
   - `t 5 5 a; b` is the statement `t 5 5 a` and a second statement `b` (a warning). `t 5 5 a\; b` draws `a; b`.
   - `#` starts a comment only at the start of a statement, or when a space or the end of the line follows it. `Issue #42` and `#fff` in a label are plain text. `t 5 5 Hi # note` is the label `Hi`.
   - `"` toggles quote mode. Quotes protect `;` and `#`. Quote mode ends at the end of the line: a lone `"` warns `unterminated quote, closed at end of line` and does not swallow the next lines.
   - A backslash before anything else is drawn: `C:\temp` is `C:\temp`. Details: [6.1](#61-statements-and-comments), [6.3](#63-quotes-and-the-label).
2. **A trailing `.word` that is not a known flag stops the flag scan and stays in the label, with a warning.** `Visit example .com` keeps `.com` and warns `unknown flag ".com" on t, kept as label text (write \.com to make it plain text)`. Write `\.com` to draw it without a warning. A trailing flag the command knows but does not use (`.d` on `btn`) is removed and warns `has no effect`. Details: [6.5](#65-trailing-flags).
3. **Text is never measured, wrapped, clipped or aligned inside rectangles.** Long labels overflow. One line per `t` statement. Size shapes from character counts: [10.1](#101-text-fitting).
4. **All four numbers or none.** A box command with 0 to 3 leading numbers uses none of them. They become label text. A command that can dock (`nav`, `status`, `tabs`, `kbd`, `modal`, `sheet`, `toast`) with 1 to 3 numbers docks and warns; every other box command is skipped with a warning. Box commands take corners `x1 y1 x2 y2`, never `x y w h`. Details: [5.1](#51-box-and-point-commands).
5. **`style` takes the raw rest of the statement, trimmed.** `style dark` works. `style "dark"`, `style dark .f` and `style Dark` warn `unknown style` and are ignored. Style names are lower case. Details: [7.4](#74-choosing-a-style).
6. **`.N` is a text size only.** A percentage is `.pN` (`slider`, `prog`), a count is `.nN` (`list`, `table`, `chart`, `menu`). `prog .70` warns and is not applied. Details: [6.7](#67-typed-amounts).
7. **`y` of `t`, `n`, `h` is the top of the text line**, not the baseline ([`t`](#t)).
8. **Fills hide what is under them, and paint order is layer, then source order.** Write the background first and overlays last ([8](#8-layering)). Docked bars (`status`, `nav`, `tabs`, ...) take their slot in paint order too ([5.3](#53-docking)).
9. **Out-of-range numbers are clamped with a warning**, never passed on. The limits are in [11.4](#114-limits).

---

## 4. Canvas

### 4.1 Size

Default canvas: 390 x 844 (same as `phone`). The last size statement wins.

| Statement | Effect |
|---|---|
| [`WxH`](#wxh) | `W`, `H` are digits only (`390x844`) |
| [`s W H`](#s) | Two numbers. Decimals and negatives parse (then clamp). Fewer than 2 numbers: warning `needs W H`, ignored |
| [preset](#presets) | `phone`, `tablet`, `desktop`, `laptop`, `watch`, `square` |

- **Rule:** Each side is clamped to 1 .. 8192 px, and the area `W x H` to 16,777,216 px (the height is reduced to `floor(16,777,216 / W)`). A clamp warns `canvas width: you entered 9000, using 8192` ([11.4](#114-limits)).

```wf
desktop
# later size statements override earlier ones
400x300
s 400 260
```

### 4.2 Padding, frame and clipping

- **Rule:** The image is the canvas plus a padding on all four sides. Padding is 20 px, or 38 px in the `spec` style. Image size = `W + 2*pad` by `H + 2*pad`.
- **Rule:** The canvas origin is the top-left corner of the canvas, at `(pad, pad)` in the image. x grows right, y grows down.
- **Rule:** Items are clipped to the canvas rectangle. Its corners are rounded with radius = 2 x the style radius.
- **Rule:** The frame is a rounded rectangle outline (stroke = ink, width `max(1, style stroke)`) drawn on top of all items. The `blocks` style has no frame.
- The image background is the style background colour. The frame, the `spec` annotations and the rulers are drawn outside the dim and blur layers.
- The CLI option `-x` scales PNG output only ([12.2](#122-cli)).

### 4.3 Grid units

`g GX GY` divides the canvas into `GX` by `GY` cells ([`g`](#g)).

- **Rule:** x coordinates are multiplied by `W / GX`, y coordinates by `H / GY`. If `GX` (or `GY`) is 0 or never set, that axis has factor 1.
- **Rule:** `g` needs both numbers, otherwise it warns `needs GX GY` and is ignored. The last valid `g` wins, wherever it appears. It applies to all items, also earlier ones.
- **Rule:** A divisor is 0 (axis off) or has a magnitude of 0.01 .. 10,000. A smaller or larger magnitude is clamped with a warning; the sign is kept.
- **Rule:** Grid units scale only the explicit coordinates of box and point commands (`x1 y1 x2 y2`, `x y`). A scaled coordinate is clamped to -1,000,000 .. 1,000,000 with a warning.
- A negative `GX` or `GY` makes a negative factor: coordinates are mirrored.

Not scaled by the grid:

| Not scaled | Example |
|---|---|
| Text size and every typed flag (`.N`, `.pN`, `.nN`) | `t 2 2 Hi .20` is always 20 px |
| Radius `.rN` and the style radius | |
| Internal paddings, icon sizes, stroke widths | |
| Docked rectangles | `status`, `nav`, `tabs`, `kbd`, `sheet`, `modal`, `toast` without coordinates |
| Canvas size, `dim` and `blur` arguments, `z` | |

How to pick divisors that give round pixels: [10.3](#103-choosing-grid-divisors).

```wf
phone
g 39 84.4
b 2 8 37 20 Card on a 39 x 84.4 grid
btn 2 70 37 76 Go
t 3 22 Grid text stays 15 px
```

---

## 5. Coordinates and docking

### 5.1 Box and point commands

| Kind | Numbers | Commands |
|---|---|---|
| Box command | `x1 y1 x2 y2` | `a av b badge btn card chart chip chk i ico in kbd l list menu modal nav o p prog radio search seg sel sheet side slider status table tabs tip toast tog video` |
| Point command | `x y` | `t n h` |
| Setting command | see [9](#9-commands-a-z) | `g s z style dim blur`, presets, `WxH` |

- **Rule:** Numbers are read greedily from the start of the rest of the statement, up to the count the command wants. Reading stops at the first non-number ([6.2](#62-command-names-aliases-and-numbers)).
- **Rule (all four or none):** A box command with exactly 4 leading numbers uses them. With 0, 1, 2 or 3 leading numbers, none are used: the numbers are put back and become part of the label.
- **Rule:** A box command without coordinates is docked if it has a default rectangle ([5.3](#53-docking)). Otherwise it is skipped with a warning ([11.1](#111-warnings)).
- **Rule:** A dockable command with 1, 2 or 3 leading numbers still docks, and warns `has N number(s); 4 are needed for a rectangle, so it is docked and the numbers are label text`.
- **Rule:** A point command with fewer than 2 numbers is skipped with the warning `needs x y`.
- **Rule:** Every coordinate is clamped to -1,000,000 .. 1,000,000 with a warning, both as written and after grid scaling ([4.3](#43-grid-units)).
- **Rule:** A fifth number is label text: `btn 0 0 100 40 5 stars` has the label `5 stars`.

### 5.2 Corner order

- **Rule:** For all box commands except `l` and `a`, corners are normalised: if `x1 > x2` they are swapped, same for y. `b 100 50 0 0` equals `b 0 0 100 50`.
- **Rule:** `l` and `a` keep their direction. The arrowhead of `a` is at `(x2, y2)`.
- Zero and negative sizes are accepted. Corners are normalised, and a rectangle smaller than 1 px in a direction is drawn 1 px in it. The output never has a negative width, height or radius, and never `NaN` or `inf`. Components much smaller than their parts overlap their parts (see [`chart`](#chart), [`kbd`](#kbd)).

### 5.3 Docking

Docking happens at render time. Two docking cursors track the used space: `top` (starts at 0) and `bot` (starts at the canvas height H).

| Command | Default rectangle `x1 y1 x2 y2` | Cursor effect |
|---|---|---|
| `status` | `0, top, W, top+44` | `top += 44` |
| `nav` | `0, top, W, top+52` | `top += 52` |
| `tabs` | `0, bot-72, W, bot` | `bot -= 72` |
| `kbd` | `0, bot-260, W, bot` | `bot -= 260` |
| `sheet` | `0, 0.55*H, W, H` (drawn down to `H+20`) | none |
| `modal` | `w = min(W-48, 340)`, `h = 190`, centred: `((W-w)/2, (H-h)/2, (W+w)/2, (H+h)/2)` | none |
| `toast` | `w = min(W-64, 320)`, centred, `y1 = bot-60`, `y2 = bot-16` | none |

- **Rule:** Only these 7 commands dock.
- **Rule:** Docking order is paint order ([8.1](#81-paint-order)): layer first, then source order. It is not plain source order. A `z` statement or `.zN` flag can change which bar gets which slot: the item on the lower layer is docked first, so it gets the outer slot (top for `status`/`nav`, bottom for `tabs`/`kbd`).
- **Rule:** `toast` sits above the current `bot`, so it moves up if `tabs` or `kbd` were painted before it.
- **Rule:** A command with explicit coordinates never moves the cursors.
- **Rule:** Docked rectangles use canvas pixels, never grid units.
- Only box commands with explicit coordinates get a size label in the `spec` style.

```wf
phone
status
nav Title | Back | Edit
tabs Home | *Search | Me
toast Saved
```

Docking follows paint order, not the order written. Here the first `nav` is written first but sits on layer 1, so the second `nav` is painted and docked first and gets the top slot:

```wf
phone
nav Written first, docked second .z1
nav Written second, docked first
```

### 5.4 Labels that start with a number

Numbers at the start of the rest of a statement are always tried as coordinates first.

| Statement | Result |
|---|---|
| `nav 2024 Report` | 1 number, not 4: docked `nav`, label `2024 Report`, and a warning |
| `btn 0 0 100 40 5 stars` | rectangle, label `5 stars` |
| `t 10 20 30 Hi` | point `(10,20)`, label `30 Hi` |
| `t 10 20 5` | point `(10,20)`, label `5` |
| `nav 1 2 3 4` | rectangle `1 2 3 4`, no label |
| `status 9:41` | docked, label `9:41` (`9:41` is not a number) |

- **Rule:** To start a label with a number on a dockable command, put a non-number first or use explicit coordinates.
- A typo in the coordinates of a dockable command (for example `nav 0 0 100`, 3 numbers) docks it, puts the numbers in the label and warns, so the typo is visible.

```wf warn
phone
nav 2024 Report
t 20 100 30 days left
```

Start the label with a word to avoid the warning:

```wf
phone
nav Report 2024
t 20 100 30 days left
```

---

## 6. Labels, parts, flags

### 6.1 Statements and comments

- **Rule:** A statement ends at a line end or at an unquoted `;`. Line ends are `\n`, `\r\n` and a lone `\r`. Statements are trimmed (Unicode whitespace). Empty statements are dropped. A statement never spans lines.
- **Rule:** A leading byte order mark (`U+FEFF`) is removed (once).
- **Rule:** Control characters (Unicode category Cc, except tab and the line ends) are removed from the statement, with one warning per statement: `removed N control character(s)`. This includes `U+0085`. `U+2028` is not a control character: it is whitespace.
- **Rule:** A warning carries the line where its statement starts (1-based) and the statement text, cut to 80 characters ([11.1](#111-warnings)).

Escapes:

- **Rule:** A backslash before `#`, `"`, `;`, `|`, `*` or `\` makes that character plain text. The backslash is not drawn. Escapes work everywhere, also inside quotes.
- **Rule:** A backslash before a word shaped like a flag (`\.jpg`, `\.5`, `\.red`) makes the word plain text, anywhere in the label ([6.5](#65-trailing-flags)). `file\.png` is not a word that starts with a backslash: it keeps its backslash and draws `file\.png`.
- **Rule:** A backslash before anything else is kept and drawn: `C:\temp` is `C:\temp`.
- `\|` matters on commands that split parts, `\*` on a part or label that starts with `*` ([6.4](#64-parts-and-the-active-marker)). On other commands they just drop the backslash.

Comments:

- **Rule:** Outside quotes, an unescaped `#` starts a comment only (a) at the start of a statement (only whitespace since the last line end or `;`), or (b) when whitespace or the end of the line follows it. The comment runs to the end of the line, also past `;`.
- So `Issue #42` and `#fff` in the middle of a label are text, while `# note` and `t 1 1 Hi # note` are comments (the label is `Hi`). A `#` followed by a space inside a label is a comment too: write `\#` to draw it.
- `#` inside quotes is plain text. A `"` inside a comment does not toggle quote mode.

Quotes:

- **Rule:** An unescaped `"` toggles quote mode. In quote mode `;` and `#` do not end the statement or start a comment.
- **Rule:** Quote mode ends at the end of the line. A line that ends in quote mode warns `unterminated quote, closed at end of line`. The next line starts clean.

```wf
# a comment line
phone ; status          # two statements on one line
t 20 100 "a; b # c"     # quotes protect ; and #
# a quote in a comment is harmless: "
t 20 130 Issue #42 and #fff stay text
t 20 160 a\; b \# c \"d\" C:\temp
t 20 190 A photo named \.jpg
```

### 6.2 Command names, aliases and numbers

A statement is `command rest`. The command is the first run of non-whitespace characters. Everything after it is the rest.

- **Rule:** The command is lowercased (ASCII letters only) before lookup. Command names, aliases, presets and `WxH` are case-insensitive: `BTN`, `Btn` and `btn` are the same. A name with a non-ASCII character is an unknown command (warning).
- **Rule:** Labels keep their case. Flags are lower case only (`.B` is not flag-shaped and stays in the label without a warning). Style names are case-sensitive.
- **Rule:** Whitespace is any Unicode whitespace.
- **Rule:** A number is `-?digits` with an optional `.digits` part. It must be followed by whitespace, `,` or the end of the statement.

| Input | Number? |
|---|---|
| `10`, `-5`, `0.5`, `12.25` | yes |
| `.5`, `+3`, `5.`, `1e2`, `10px`, `10x`, `10-5`, `1.5.2` | no |

- **Rule:** Before each number, optional whitespace, one optional `,` and optional whitespace are skipped. So `10 20`, `10,20`, `10, 20`, `10 , 20` and `,10 ,20` give the same numbers. Two commas in a row (`10,,20`) stop number reading.
- **Rule:** A comma after the last number stays in the label: `btn 0 0 100 40, hi` has the label `, hi`, and `btn 10,20,30,40,Go` has the label `,Go`.

Aliases (resolved after lowercasing; only these 12 exist):

| Alias | Command | Alias | Command |
|---|---|---|---|
| `box` | `b` | `button` | `btn` |
| `img` | `i` | `avatar` | `av` |
| `text` | `t` | `toggle` | `tog` |
| `line` | `l` | `check` | `chk` |
| `arrow` | `a` | `para` | `p` |
| `note` | `n` | `input` | `in` |

### 6.3 Quotes and the label

- **Rule:** The label is what is left after the numbers and the trailing flags are removed. The remaining words are joined with single spaces: runs of whitespace collapse to one space, also inside quotes.
- **Rule:** Quote stripping happens next. If the joined label starts with `"` and ends with an unescaped `"` and has at least 2 characters, that outer pair is removed. Spaces next to the quotes stay: `"  hi  "` gives ` hi ` (one space each side), and `" "` draws a single space.
- **Rule:** Other `"` characters stay in the label and toggle quote mode. To draw a `"` write `\"`.
- **Rule:** The escapes ([6.1](#61-statements-and-comments)) are removed last, when the text is drawn. The label of a warning is the statement as written.
- To keep a flag-like word at the end of a label, escape it: `Save \.5` is the label `Save .5` ([6.5](#65-trailing-flags)). Quotes do not protect it: `"Save .5"` ends in `.5"`, which is not a flag, so the label is `Save .5` as well, but `"Hi" .5` has the size flag `.5`.

### 6.4 Parts and the active marker

- **Rule:** Only these commands split the label at `|`: `list seg side table nav tabs modal menu`. On every other command the `|` is drawn as text (`t 1 1 a | b` draws `a | b`).
- **Rule:** For these commands the label is split at every unescaped `|`. `\|` stays inside the part and is drawn as `|`. Each part is trimmed. An empty label has no parts. A trailing or doubled `|` creates an empty part (`A|B|` has 3 parts).
- **Rule:** At most 100 parts are used. The rest are dropped with the warning `parts: more than 100 parts, the rest are dropped`.
- **Rule:** A part that starts with an unescaped `*` is active. One leading `*` is removed from the part text. The text is not trimmed again: `* hi` gives ` hi`. `\*hi` is the inactive part `*hi`.
- **Rule:** `chk`, `radio` and `tog` do not split. They look only at an unescaped `*` at the very start of the whole label: it switches the control on and is removed (once). `* hi` is on, with the text ` hi`. `\*` draws the star and leaves the control off.
- `*` has no meaning on other commands: it is drawn as text (`\*` drops the backslash).

Effect of an active part:

| Command | Active part effect |
|---|---|
| `list` | row filled with the selection fill ([7.1](#71-colour-roles)), bold text |
| `menu` | row filled with the selection fill, bold text |
| `seg` | segment filled with the accent colour (the style's ink), text in the button text colour, bold |
| `side` | row filled with the selection fill, bold text |
| `tabs` | icon box filled with ink, bold text |
| `modal` | button filled with the selection fill, bold text, only on parts 3 and up (the buttons) |
| `nav`, `table` | the `*` is removed, nothing else changes. The same holds for the title and body parts of `modal` |

### 6.5 Trailing flags

- **Rule:** The statement rest is split into words (whitespace-separated). The scan goes from the END, word by word. A flag-shaped word matches `^\.[a-z]*\d*$` with at least one character after the dot. The scan stops at the first word that is not a flag of the command; that word and everything left of it is the label.
- **Rule:** The flag vocabulary is: `.zN .rN .pN .nN .N` and the named flags `b c r m f o d s n on x red green blue orange gray`. `.z` and `.p` without digits are not in it.
- **Rule:** A flag-shaped word that is NOT in the vocabulary (`.jpg`, `.com`, `.z`, `.p`, `.zero`) stops the scan. It stays in the label, and the statement warns `unknown flag ".jpg" on t, kept as label text (write \.jpg to make it plain text)`. A word that is not flag-shaped (`.B`, `.2.5`, `.z-1`, `5.`) stops the scan without a warning.
- **Rule:** A word in the vocabulary that the command does not use is removed (it is not label text) and warns `flag ".d" has no effect on btn`. The scan continues left. The table of what each command uses is in [6.6](#66-named-flags) to [6.9](#69-colour-flags).
- **Rule:** A flag is only a flag at the end. `Save .5 now` keeps `.5` in the label, without a warning. To keep a flag-shaped word at the end of the label, write a backslash before it: `Visit example \.com`.
- **Rule:** Each flag word is classified in this order:

| Form | Kind | Meaning |
|---|---|---|
| `.zN` (`z` + digits) | layer flag | item layer = N, any command ([8.1](#81-paint-order)) |
| `.rN` (`r` + digits) | radius flag | corner radius N px ([6.8](#68-radius-flag-rn)) |
| `.pN` (`p` + digits) | percent flag | percentage ([6.7](#67-typed-amounts)) |
| `.nN` (`n` + digits) | count flag | number of rows, bars or body rows ([6.7](#67-typed-amounts)) |
| `.N` (digits only) | size flag | text size ([6.7](#67-typed-amounts)) |
| `.b .c .r .m .f .o .d .s .n .on .x` | named flag | [6.6](#66-named-flags) |
| `.red .green .blue .orange .gray` | colour flag | [6.9](#69-colour-flags) |

- **Rule:** If a kind appears more than once, the leftmost occurrence wins (words are removed right to left, later removals overwrite). A duplicate is still removed and clamped like the first.
- `.r` and `.n` (no digits) are named flags (right anchor, ink arrow). `.r8` and `.n4` have digits and are the radius and count flags. `.on` and `.o` are different names, and `.b` is the bold flag, not the start of `.blue`: words are matched whole.
- Flags cannot be negative or decimal: `.z-1` and `.2.5` are not flags and stay in the label.

```wf warn
t 20 20 Photo .jpg
```

### 6.6 Named flags

| Flag | Commands | Effect |
|---|---|---|
| `.b` | `t n` | bold text. (`h` is always bold: `.b` on `h` warns `has no effect`) |
| `.c` | `t n h` | centre anchor: x is the text centre. `.c` wins over `.r` |
| `.r` | `t n h` | right anchor: x is the text end |
| `.m` | `t h` | muted colour. `n` is always drawn in ink: `.m` on `n` warns `has no effect` |
| `.f` | `b i video o chip` | fill with the strong colour (`av` is always filled: `.f` on `av` warns). Opacity: [8.2](#82-opaque-and-transparent-components) |
| `.o` | `b i video` | fill with the surface colour. Opacity: [8.2](#82-opaque-and-transparent-components) |
| `.d` | `b i video l a` | dashed stroke (`6 4`) |
| `.s` | `btn` | secondary button: ink outline, ink text, no fill |
| `.n` | `a` | arrow in ink |
| `.on` | `chk radio tog` | switched on (same as a leading `*` on the label) |
| `.x` | `list` | no row chevron (text, separators and placeholder lines are unchanged) |
| `.red .green .blue .orange .gray` | every box command and `t n h` | colour ([6.9](#69-colour-flags)) |

A named flag on a command that is not listed for it (`.d` on `o`, `av` or `btn`) is removed from the label and warns `flag ".d" has no effect on btn`.

### 6.7 Typed amounts

Three flags carry a number, each with its own meaning. The meaning is in the name, not in the command.

| Flag | Meaning | Commands | Default | Range |
|---|---|---|---|---|
| `.N` | nominal text size in px | `t n h b` | `t` 15, `n` 12, `h` 24, `b` 14 | 1 .. 512 |
| `.pN` | percent of the width | `slider` (handle position), `prog` (filled part) | 50 | 0 .. 100 |
| `.nN` | count | `list` and `menu` (rows, only when the label is empty), `table` (body rows; a header row is added), `chart` (bars) | `list` 4, `menu` 4, `table` 4, `chart` 6 | 0 .. 1000 |

- **Rule:** Plain `.N` is only a text size. On `slider` and `prog` it warns `".65" is a text size; use .p65`, on `list`, `table`, `chart` and `menu` it warns `".5" is a text size; use .n5`. In both cases it is not applied (the default stays). On every other command (all box commands except `b`) it warns `has no effect`. On `b` it sizes the label: `b 8 8 48 44 logo .11` draws `logo` at 11 px (times the font factor, like `t`).
- **Rule:** `.pN` on any other command, and `.nN` on any other command, warn `has no effect` and are removed.
- **Rule:** Zero is a real zero. `.p0` is 0 percent (an empty bar, a handle at the left end). `.n0` draws no rows or bars: `list` has no rows, `chart` has only its axes, `table` has only its header row. A `list` with a label ignores `.nN`: the number of parts is the number of rows.
- **Rule:** `.0` as a text size is clamped to 1 with the warning `text size: you entered 0, using 1`.
- **Rule:** A value over its range is clamped with a warning, for example `.p150` gives `percent: you entered 150, using 100` ([11.4](#114-limits)).
- Amounts have no unit scaling: they ignore the grid ([4.3](#43-grid-units)).

### 6.8 Radius flag `.rN`

- **Rule:** `.rN` sets the corner radius in px on: `b i video btn in seg sel card modal sheet menu`. On every other command it warns `has no effect`.
- **Rule:** `N` is clamped to 0 .. 1,000,000 (warning), and the radius used is further limited to `min(w, h)/2`. `.r0` gives square corners.
- Without `.rN`: `b i video btn in seg sel` use the style radius, `card` and `menu` 1.5 x, `modal` 2 x, `sheet` 16. `tip` has a fixed radius of 4 and no `.rN`.

### 6.9 Colour flags

`.red .green .blue .orange .gray` draw one item in that colour. They work in every style: each style defines its own shade of the five ([7.1](#71-colour-roles)), so the same file looks right everywhere and never warns for a style.

- **Rule:** A colour flag is accepted on every drawable command: all 35 box commands and `t n h`. On `dim` and `blur` it warns `has no effect`.
- **Rule:** Two colour flags on one statement: the leftmost wins (`.red .blue` is red).
- **Rule:** The flag replaces three of the style's colours, for that item only: ink, accent and strong ([7.1](#71-colour-roles)). Background, surface, muted and button text keep their style values. Other items are not affected.
- **Rule:** The coloured parts are strokes and outlines, the text of `t n h` and of controls without a fill, and the accent and strong fills. The selection fill ([7.1](#71-colour-roles)) of the active `list` row, `menu` row, `side` row and `modal` button is the colour too (the text on it is button text); the ink-filled icon of the active `tab` is the colour.
- **Rule:** Text or a mark drawn ON a coloured fill uses the button text colour of the style, so it stays readable: the initials of `av`, the label of `b`, `o` and `chip` with `.f`, the label of `btn`, `badge`, the active part of `seg`, the header text of `table`, the active row of `side`, `menu` and `list`, the active button of `modal`, the label of `toast`.
- **Rule:** A track or background that shows the remaining part keeps its normal style colour, so the amount stays visible: the track of `prog` and `slider`, the off track of `tog`, the background of `seg` in `blocks`.
- **Rule:** In `chart` the highlighted bar (the second-last) has the colour; the other bars have 40 % of it over the background colour of the style.
- In `blocks` the flag makes bars and fills coloured.

What takes the colour is whatever the command draws in ink, accent or strong ([7.1](#71-colour-roles)):

| Command | Takes the colour | Keeps the style colour |
|---|---|---|
| `t h` | text | `.m` text (muted) |
| `n` | text | |
| `b` | outline, label, `.f` fill | `.o` fill; with `.f` the label is button text |
| `i video` | outline, `.f` fill, play triangle (`video`) | diagonals, label strip and label, `.o` fill |
| `o` | outline, `.f` fill, label | with `.f` the label is button text |
| `av` | disc fill, outline | initials (button text) |
| `l` | line | |
| `a` | line and arrowhead (also with `.n`) | |
| `btn` | fill and outline; with `.s` outline and text | text on the fill (button text); in `blocks` a `.s` button has a coloured fill, so its text is button text |
| `in` | outline | placeholder |
| `search` | outline, magnifier | label |
| `chk radio` | outline, label, mark | in `blocks` a checked `chk` has a coloured box, so its mark is button text |
| `tog` | label, outline, the track fill when on | the track fill when off, knob |
| `slider` | handle outline, filled part | rest of the track |
| `prog` | filled part | track |
| `list` | row text | separators, chevrons, placeholder lines |
| `seg` | outline, inactive labels, dividers, active fill | active label (button text), background in `blocks` |
| `sel` | outline, label, chevron | |
| `chip` | outline, `.f` fill, label | with `.f` (and in `blocks`) the label is button text |
| `badge` | fill | label (button text) |
| `card` | outline, title, image area fill | diagonals, text lines |
| `menu` | outline, row text | dividers, placeholder lines |
| `modal` | outline, title, button text | body text, separators |
| `sheet` | outline, title | grab handle |
| `tip` | bubble and pointer | label (button text) |
| `toast` | pill | label (button text) |
| `table` | outline, header fill | header text (button text), separators, body cell bars |
| `side` | border, icons and labels, active row fill | icon and label of the active row (button text) |
| `chart` | axes, bar outlines, the highlighted bar | the other bars: 40 % of the colour over the background |
| `kbd` | panel, top line, key outlines | key fill |
| `nav` | title, border, back and action text, chevron | |
| `tabs` | icons, labels, active highlight, border | |
| `status` | text, battery, signal | |
| `ico` | outline, circle (named icon: its strokes) | |
| `p` | nothing: it is drawn in the muted colour | all |

Ink, accent and strong become one colour, so some parts that a style tells apart are told apart in another way: text on a coloured fill is button text, tracks keep their colour, and `chart` shades the bars that are not highlighted. Parts that are only an outline and a label (`b`, `sel`, `in`) are one colour.

- For coloured text on a filled part (a label in the colour on a `b ... .o`), put the text in its own `t` with a colour flag over a plain `b ... .o`.

```wf
phone
t 20 20 Error in red .red
t 20 50 Saved in green .green .b
btn 20 90 200 134 Delete .red
btn 20 150 200 194 Retry .s .orange
badge 20 210 50 232 3 .blue
chk 20 250 200 280 Gray label .gray .on
b 20 300 200 360 Orange outline .orange .d
```

### 6.10 Includes (`use`)

`use PATH` puts the statements of another file here, so a screen can be built from parts (a header, a tab bar, a set of icons). It is an include and nothing more: a part has no parameters, blocks or variables.

- **Rule:** `use PATH` is a statement on its own. `PATH` is the rest of the statement, trimmed. One pair of surrounding double quotes is removed, so `use "my parts/header.wf"` works. There are no flags and no numbers. The path must end in `.wf` (upper or lower case). A path with another extension, or none, is skipped with `use only takes .wf files; "PATH" skipped` and the file is not read, not even to see if it exists. The reason: a future renderer or viewer can then treat every included file as a `.wf` file and render it without further checks. An empty path warns `use needs a file path`.
- **Rule:** The statements of the included file are spliced in at that point, as if they were written there. Layers, colours and flags work as in the file; the part starts on the layer that is current in the including file.
- **Rule:** A part cannot set the canvas: `WxH`, the presets, `s`, `g` and `style` in an included file are ignored, without a warning. Only the top file sets the canvas, so a part can carry its own preview canvas and still be included.
- **Rule:** `z` set inside an included file is local to it: when the include ends, the layer of the including file is back.
- **Rule:** A relative path is relative to the directory of the file that contains the `use`. For text that is not a file (a command line argument, stdin) it is relative to the working directory. An absolute path is allowed. A path is shown in messages as it is joined (`parts/header.wf`), not resolved further.
- **Rule:** Includes nest, to at most 16 files deep (the top file is not counted). The same file may be included several times. An include that would enter a file that is already being read (a cycle) is skipped with `use cycle: a.wf -> b.wf -> a.wf`. Over the depth it is skipped with `use: too deep (more than 16 nested files)`. One run includes at most 256 files in total (every inclusion counts, also of the same file); from the 257th on the `use` lines are skipped, with one warning `use: more than 256 included files, the rest are skipped` at the first one. A file that cannot be read is skipped with `use: cannot read "PATH": REASON`. Every skipped `use` warns at its own line, in the file that contains it.
- **Rule:** Included statements count toward the limits ([11.4](#114-limits)): the statement cap counts all statements of all files, and each file has the source size cap.
- **Rule:** Where files cannot be read (the playground, the library without a file resolver) `use` is skipped with `use needs files; not available here`.
- **Rule:** A warning or a `wf validate` finding in an included file names the file: its `-->` line reads `parts/header.wf:3:1`. See [11.1](#111-warnings) and [Check mode](#check-mode).

The wf blocks of this document are rendered without files, so the example is plain text:

```text
# screen.wf
phone
use parts/header.wf       # parts/header.wf holds a nav, may start with its own "phone"
t 20 120 Body text

# parts/header.wf
phone
z 5
nav Inbox | Back | Edit
```

---

## 7. Styles

A style controls colours, stroke width, font and size factor, hand-drawn wobble, double stroking and hatch fills, default corner radius, a background grid, upper-casing, `spec` annotations, the `blocks` mode and the default `dim` opacity. A style never changes the geometry that the file specifies.

### 7.1 Colour roles

| Role | Used for |
|---|---|
| background | image and canvas background, `i` label strip, `toast` and `tip` text |
| surface | fill of `.o`, `card`, `menu`, `modal`, `sheet`, `nav`, `tabs`, `side`, key caps, slider handle |
| ink | text, outlines, the frame, `toast` pill, `tip` bubble |
| strong | `.f` fills, `av`, progress track, selected rows, table header, keyboard |
| selection fill | derived, not a field: the strong colour mixed 25 % toward ink. Behind the active (`*`) row of `list`, `menu` and `side` and the active button of `modal`; clearly visible on the surface in every style, and no weight is needed to tell it apart |
| muted | placeholders, separators, placeholder lines, `.m` text |
| accent | `btn`, `badge`, active `seg` part, `prog`, `slider`, switches that are on, check and radio marks, highlighted `chart` bar, `n`, `.n`, `nav` back and action. Always a base colour: equal to ink in every style except `blocks` (neutral grey `#6b7280`) |
| marks | `spec` rulers and size labels (magenta `#d6249f`, all styles share the field, only `spec` draws it) |
| button text | text on accent fills (`btn`, `badge`, active `seg` part) |

No style adds colour by itself. Primary elements use an ink fill, selected rows use the strong (neutral) fill, and colour comes only from the colour flags ([6.9](#69-colour-flags)). Styles whose base colours are not neutral: `terminal` (green ink), `blueprint` (blue paper), `whiteboard` (navy ink).

Every colour per style. The `dim` column is the default opacity of [`dim`](#dim).

| Style | Background | Surface | Ink | Strong | Muted | Accent | Button text | Dim |
|---|---|---|---|---|---|---|---|---|
| `clean` (default) | `#ffffff` | `#ffffff` | `#2b2f36` | `#e9ecf0` | `#a3a9b3` | `#2b2f36` | `#ffffff` | 0.45 |
| `sketch` | `#fbf8f1` | `#fbf8f1` | `#33312e` | `#cfc8b8` | `#9b958a` | `#33312e` | `#ffffff` | 0.45 |
| `drawn` | `#ffffff` | `#ffffff` | `#1e1e1e` | `#b8c4d6` | `#8a8f98` | `#1e1e1e` | `#ffffff` | 0.45 |
| `blueprint` | `#1d4f91` | `#1d4f91` | `#eaf2ff` | `#3566a8` | `#8fb3e6` | `#eaf2ff` | `#1d4f91` | 0.55 |
| `dark` | `#15171c` | `#1b1e25` | `#d8dce4` | `#2a2f3a` | `#5d6470` | `#d8dce4` | `#0d1017` | 0.6 |
| `whiteboard` | `#fdfdfd` | `#fdfdfd` | `#1e3a8a` | `#dbe4f5` | `#94a3b8` | `#1e3a8a` | `#ffffff` | 0.45 |
| `notebook` | `#fffef8` | `#fffef8` | `#55585e` | `#c4c4c4` | `#a9abb0` | `#55585e` | `#ffffff` | 0.45 |
| `terminal` | `#0b0f0b` | `#0b0f0b` | `#39ff7a` | `#123a1f` | `#1f8a45` | `#39ff7a` | `#0b0f0b` | 0.6 |
| `blocks` | `#eef0f3` | `#ffffff` | `#9aa1ac` | `#d3d7dd` | `#c3c8d0` | `#6b7280` | `#ffffff` | 0.45 |
| `spec` | `#ffffff` | `#ffffff` | `#4b5563` | `#e9ecf0` | `#a3a9b3` | `#4b5563` | `#ffffff` | 0.45 |
| `bold` | `#ffffff` | `#ffffff` | `#000000` | `#dddddd` | `#777777` | `#000000` | `#ffffff` | 0.45 |

Shades of the colour flags ([6.9](#69-colour-flags)). Every shade has a contrast of at least 3.0 against the style's background, its surface colour and its button text colour.

| Style | `.red` | `.green` | `.blue` | `.orange` | `.gray` |
|---|---|---|---|---|---|
| `clean` | `#d92d20` | `#15803d` | `#2563eb` | `#c2410c` | `#6b7280` |
| `sketch` | `#c8321f` | `#3f7d3a` | `#2e5fa8` | `#b8590a` | `#6f6a60` |
| `drawn` | `#e03131` | `#2f9e44` | `#1971c2` | `#e8590c` | `#6c757d` |
| `blueprint` | `#ff8a8a` | `#7be0a0` | `#a9c8ff` | `#ffb870` | `#c4d0e0` |
| `dark` | `#ff6b6b` | `#5fd38d` | `#7aa2ff` | `#ffa94d` | `#9aa3b2` |
| `whiteboard` | `#d12020` | `#1b7f3a` | `#1d4ed8` | `#c2530a` | `#64748b` |
| `notebook` | `#c0392b` | `#2f7d4f` | `#2a6fdb` | `#b45309` | `#6b6e75` |
| `terminal` | `#ff5f5f` | `#39ff7a` | `#5fa8ff` | `#ffa640` | `#8f9a90` |
| `blocks` | `#c23b3b` | `#2f8a57` | `#3b6fd4` | `#c2570c` | `#6b7280` |
| `spec` | `#d92d20` | `#15803d` | `#1d4ed8` | `#c2410c` | `#6b7280` |
| `bold` | `#d00000` | `#007a33` | `#0033cc` | `#cc5500` | `#555555` |

### 7.2 Stroke, font, radius and extras

Font class: plain (`Inter`, fallback Liberation Sans), hand-drawn (a different family per style), mono (`Share Tech Mono`). The CLI embeds all the fonts for PNG output. The font factor multiplies every text size: drawn size = nominal size x font factor.

| Style | Stroke | Font class and family | Font factor | Radius | Wobble | Extras |
|---|---|---|---|---|---|---|
| `clean` | 1.5 | plain | 1.00 | 6 | none | none |
| `sketch` | 1.6 | hand-drawn, Patrick Hand | 1.15 | 0 | 1.6 | double stroke, hatch fills |
| `drawn` | 1.7 | hand-drawn, Indie Flower | 1.12 | 9 | 2.1 | double stroke, hatch fills |
| `blueprint` | 1.2 | mono | 0.92 | 0 | none | line grid every 20 px, UPPER-CASE text |
| `dark` | 1.5 | plain | 1.00 | 8 | none | none |
| `whiteboard` | 3.0 | hand-drawn, Permanent Marker | 0.95 | 0 | 1.3 | single stroke |
| `notebook` | 1.1 | hand-drawn, Kalam | 1.05 | 0 | 1.1 | dot grid every 16 px, double stroke, hatch fills |
| `terminal` | 1.0 | mono | 0.92 | 0 | none | none |
| `blocks` | none (0) | plain | 1.00 | 8 | none | no outlines, no frame, text drawn as bars |
| `spec` | 1.0 | plain (rulers and size labels in mono) | 1.00 | 0 | none | rulers, size labels, padding 38 |
| `bold` | 3.5 | plain, bold weight | 1.08 | 10 | none | none |

### 7.3 Style details

- `spec`: box commands with explicit coordinates (not `l`, not `a`, not docked) get a small label `x,y W×H` at their top-left (it uses the character `×`, not `x`), in rounded canvas pixels. Rulers with ticks every 50 px and numbers every 100 px are drawn above and left of the canvas.
- `blocks`: text becomes grey rounded bars of width `max(size, chars * size * 0.5)` and height `0.55 * size`. Outlines vanish, shapes get fills, `i`, `video` and `card` images are plain blocks.
- `blueprint`: all text is upper-cased.
- Hand-drawn styles (`sketch`, `drawn`, `whiteboard`, `notebook`) wobble every line, outline and ellipse using the seeded generator ([12.3](#123-determinism-and-seed)). Hatch fills: [8.2](#82-opaque-and-transparent-components).

### 7.4 Choosing a style

Order of precedence, highest first:

1. CLI `-s NAME`.
2. The last `style NAME` statement in the file.
3. `clean`.

- **Rule:** The CLI option wins over the `style` statement.
- **Rule:** `-s all` and `-s a,b,c` render a sheet of tiles. The `style` statement is ignored in a sheet.
- **Rule:** `style` takes the whole rest of the statement, trimmed, as the name. Names are case-sensitive and there is no quote handling or flag stripping: `style "dark"` and `style dark .f` are not `dark`.
- **Rule:** An unknown name warns `unknown style "x"; valid: clean, sketch, drawn, ...` (the name is cut to 24 characters) and is ignored: the statement sets nothing, so an earlier valid `style` statement stays. This also holds for `style` without a name and for `-s nosuch`. Each unknown name in a `-s a,b` list warns once and is skipped; if no name is left, one image is rendered the default way (the `style` statement, else `clean`).
- Custom themes are not supported: only the 11 built-in styles exist.

```wf
phone
style blueprint
b 20 20 370 100 Plan
t 20 120 Labels are upper-case here
```

---

## 8. Layering

### 8.1 Paint order

- **Rule:** Items are sorted by layer (ascending), then by source order. The sort is stable. Items are painted in that order: later items paint over earlier ones.
- **Rule:** The layer of an item is the value set by the last [`z N`](#z) statement before it (default 0), unless the item has a `.zN` flag, which overrides it for that item only.
- `z N` takes one number (decimals and negatives allowed: `z -1`, `z 1.5`). `z` without a valid number warns `needs a layer number; using 0` and resets to 0 (`z 5px` also).
- `.zN` takes digits only, so layers from flags are integers `>= 0`.
- **Rule:** A layer is clamped to -1,000,000 .. 1,000,000 with a warning (`layer: you entered 2000000, using 1000000`).
- `wf validate` does not report an `overlap` between two items on different layers: the higher one is drawn over the lower on purpose ([Check mode](#check-mode)).
- [`dim`](#dim) and [`blur`](#blur) are items. They have a layer like any other item and affect only items painted before them.
- **Rule:** The docking cursors ([5.3](#53-docking)) follow this sorted order: layer first, then source order. A docked bar written first on a higher layer is docked after a bar written later on a lower layer.

```wf
phone
z 1
t 20 60 Painted second, written first
z 0
b 10 10 380 150 Painted first
btn 20 200 370 244 Top .z5
```

### 8.2 Opaque and transparent components

A component is opaque if it paints a fill that hides what is under it. Outline-only components are transparent: earlier content shows through them.

| Class | Components |
|---|---|
| Always opaque | `av`, `badge`, `btn` (not with `.s`), `card`, `kbd`, `menu`, `modal`, `nav`, `prog`, `sheet`, `side`, `tabs`, `tip`, `toast`, `tog` (the switch track) |
| Opaque with a fill flag | `b`, `i`, `video` with `.f` or `.o`. `o` and `chip` with `.f` |
| Transparent | `b i video o chip` without a fill flag, `btn .s`, `in search sel seg list table chart chk radio slider status ico p l a t h n` |

- Parts of transparent components can be filled (the `table` header row, `chart` bars, the active `seg` segment). The rest of the component stays transparent.
- **Exception, hatching:** in `sketch`, `drawn` and `notebook`, `.f` on `b`, `i` and `video` draws hatch lines instead of a solid fill when the radius is smaller than a third of the height. Hatch lines do not hide what is under them. `.o` on `i` and `video` is hatched the same way (with the surface colour). `.o` on `b`, `.f` on `o` and `.f` on `chip` are solid in every style. A large radius (`.r` of at least a third of the height) makes `.f` solid again.
- In `blocks`, `b i video in search sel seg chip table ico`, the box of `chk` and the circle of `radio`, and the rows of `list` get fills, so they hide what is under them. `o`, `l`, `a`, `slider`, `p` and `chart` do not.
- To place a transparent component over a busy area, put an opaque `b ... .o` under it. A fill drawn after text covers the text (`o ... .f` after a `t` hides it).

---

## 9. Commands A-Z

Entry format: syntax, then a line `Alias / Parts / Flags / Docks / Opaque`, then notes and an example. Text sizes are nominal ([2](#2-glossary)); the drawn size is nominal x font factor. "Label" means the label after numbers and flags ([6.3](#63-quotes-and-the-label)). "Rectangle" is `x1 y1 x2 y2` ([5.1](#51-box-and-point-commands)). The `Flags:` line lists the flags a command uses besides `.zN` (all commands) and the colour flags (all box and point commands, [6.9](#69-colour-flags)); any other flag warns ([6.5](#65-trailing-flags)).

### `a`

`a x1 y1 x2 y2` : arrow. Line from point 1 to point 2 with an arrowhead (two 9 px barbs, +/-0.45 rad) at `(x2, y2)`.

Alias: `arrow`. Parts: no. Flags: `.d` dashed, `.n` ink colour. Docks: no. Opaque: no. The label is ignored. Direction is kept (no corner normalisation).

```wf
a 10 10 200 80 .n
```

### `av`

`av x1 y1 x2 y2 [initials]` : avatar. Ellipse inscribed in the rectangle, always filled with the strong colour. The label is drawn centred, bold, size `min(14, 0.4 * h)`.

Alias: `avatar`. Parts: no. Flags: none. Docks: no. Opaque: yes.

```wf
av 10 10 60 60 AB
```

### `b`

`b x1 y1 x2 y2 [label]` : the plain rectangle (alias `box`). The label is always centred in the rectangle, 14 px (or `.N`), not bold. To title a container, draw the title with a separate `t` or `h`.

Alias: `box`. Parts: no. Flags: `.f` strong fill, `.o` surface fill, `.d` dashed, `.rN`, `.N` label size. Docks: no. Opaque: only with `.f` or `.o` ([8.2](#82-opaque-and-transparent-components)).

```wf
b 10 10 200 80 Centred label .f
b 8 90 48 126 logo .o .11
```

### `badge`

`badge x1 y1 x2 y2 [label]` : ink-filled pill (radius h/2), bold label 11 px in the button text colour, centred. Use at least 18 px height.

Parts: no. Flags: none. Docks: no. Opaque: yes.

```wf
badge 10 10 40 28 12
```

### `blur`

`blur [RADIUS]` : blurs everything painted before it ([8.1](#81-paint-order)). The argument is the Gaussian standard deviation in px (default 4). `blur 0` is valid. The radius is clamped to 0 .. 50 with a warning, so a negative value gives 0. At most 8 `blur` statements are used: the later ones warn and are ignored ([11.4](#114-limits)).

Flags: `.zN` only (a colour flag warns). The label is ignored. Opaque: not applicable.

- **Rule:** Everything painted so far is wrapped in one group with an opaque background-colour rectangle behind it, and that group is blurred. A second `blur` wraps the first group again, so the blur adds up.
- **Rule:** The background grid of `blueprint` and `notebook` is behind the canvas content. The opaque group background covers it, so the grid is gone inside the canvas after a `blur` (it stays in the padding).
- Items after the `blur` are sharp. Recipe: [10.4](#104-dialog-and-sheet-over-a-page).

```wf
b 20 20 370 200 Background content
blur 6
```

### `btn`

`btn x1 y1 x2 y2 label` : button. Solid ink fill and outline, bold 14 px label in the button text colour, centred. With `.s`: no fill, ink outline, ink text (the secondary button).

Parts: no. Flags: `.s`, `.rN`. Docks: no. Opaque: yes, except with `.s`.

```wf
btn 16 20 374 64 Send
btn 16 80 374 124 Cancel .s
```

### `card`

`card x1 y1 x2 y2 [title]` : card. Surface fill, radius 1.5 x the style radius. The top 55% is an image area (strong fill, diagonals). Below: a bold 14 px title at `x1+12` (default `Title`) and grey text lines down to `y2-8`.

Parts: no. Flags: `.rN`. Docks: no. Opaque: yes.

```wf
card 10 10 190 160 Trip
```

### `chart`

`chart x1 y1 x2 y2` : bar chart. `.nN` bars (default 6, 0 to 1000; `.n0` draws only the axes) with random heights (25% to 95% of `h - 12`, seeded, [12.3](#123-determinism-and-seed)). The second-last bar is drawn in ink. Axes on the left and bottom. The label is ignored.

Parts: no. Flags: `.nN` (plain `.N` warns `use .nN`). Docks: no. Opaque: no (bars are filled, the rest is not).

Minimum size: `w >= 16 + 8 * bars` and `h > 12`. A smaller chart still gives valid SVG, but the bars overlap and spill past the left edge of the rectangle.

```wf
chart 10 10 190 120 .n5
```

### `chip`

`chip x1 y1 x2 y2 [label]` : pill (radius h/2), label centred, 12 px. Without `.f` it is an outline.

Parts: no. Flags: `.f`. Docks: no. Opaque: only with `.f`.

```wf
chip 10 10 80 38 Tag .f
```

### `chk`

`chk x1 y1 x2 y2 [label]` : checkbox. A square of `min(h, 18)` at the left, vertically centred, with a check mark in ink when on. The 14 px label starts at `x1 + size + 9`.

Parts: no (only the leading `*` counts, [6.4](#64-parts-and-the-active-marker)). Flags: `.on`. Docks: no. Opaque: no. On when `.on` is given or the label starts with `*`.

```wf
chk 10 10 200 40 *Remember me
```

### `dim`

`dim [PERCENT]` : paints a black rectangle over the whole canvas with opacity `PERCENT / 100`. Without a number the opacity is the style default ([7.1](#71-colour-roles): 0.45, 0.55 `blueprint`, 0.6 `dark` and `terminal`). `dim 0` is opacity 0 (invisible), not the default.

Flags: `.zN` only (a colour flag warns). The label is ignored.

- **Rule:** It darkens everything painted before it in paint order. Items after it are not darkened.
- **Rule:** `PERCENT` is clamped to 0 .. 100 with a warning (`dim 150` gives `dim: you entered 150, using 100`). Several `dim` statements stack.

```wf
b 20 20 370 200 Page
dim 40
```

### `g`

`g GX GY` : sets grid units ([4.3](#43-grid-units)). Needs both numbers, otherwise it warns `needs GX GY` and is ignored. Creates no item.

```wf
g 39 84.4
b 2 8 37 20 Card
```

### `h`

`h x y label` : heading. Default nominal size 24, bold, ink colour. `y` is the top of the text line.

Parts: no. Flags: `.c`, `.r`, `.m`, `.N` (`.b` warns: `h` is always bold). Docks: no. Opaque: no.

```wf
h 20 20 Heading
```

### `i`

`i x1 y1 x2 y2 [label]` : image placeholder. A rectangle with two diagonals. A non-empty label is drawn in the centre (13 px, muted) on a background-coloured strip 20 px high and `7.5 * font factor` px per UTF-16 unit plus 12 px wide. In `blocks`: a filled block, no diagonals, no label.

Alias: `img`. Parts: no. Flags: `.f`, `.o`, `.d`, `.rN`. Docks: no. Opaque: only with a fill flag ([8.2](#82-opaque-and-transparent-components)).

```wf
i 10 10 200 120 Photo
```

### `ico`

`ico x1 y1 x2 y2 [name]` : icon. With no label: a placeholder, a rounded square (radius 22% of the short side) with a circle (20% of w and h); in `blocks`: a filled square. With a name as the label: that icon, drawn as line art with no frame.

- **Rule:** The name is matched case-insensitively against exactly these 24: `gear home user plus search bell menu close check more chevron arrow folder file trash edit star heart mail calendar lock download link info`. `chevron` and `arrow` point right, `more` is three dots in a row, `menu` is three lines, `close` is a cross.
- **Rule:** The glyph is scaled evenly to 92% of the short side of the box and centred, so a box that is not square leaves room on the long side. Strokes have the style's normal stroke width (2.5 px in `blocks`, which has none) and use the ink colour, or the colour flag. Only the dots of `more` and `info` are filled. Wobble and double strokes of the hand-drawn styles apply.
- **Rule:** An unknown name keeps the placeholder and warns `unknown icon "foo"; known: gear, home, ...` (the name is cut to 24 characters, all 24 names are listed). The name is not drawn as text, so `wf validate` does not look for its glyphs.

Parts: no. Flags: none. Docks: no. Opaque: no.

```wf
ico 10 10 50 50
ico 60 10 100 50 gear
ico 110 10 150 50 heart .red
```

### `in`

`in x1 y1 x2 y2 [placeholder]` : text field. An outline. The label is the muted placeholder, 14 px, 12 px from the left, vertically centred.

Alias: `input`. Parts: no. Flags: `.rN`. Docks: no. Opaque: no.

```wf
in 10 10 300 54 Email address
```

### `kbd`

`kbd [x1 y1 x2 y2]` : on-screen keyboard, 4 rows of keys (10, 9, 7 and 3 keys) on a strong-colour panel. The label is ignored.

Parts: no. Flags: none. Docks: yes, `0, bot-260, W, bot` (260 px at the bottom). Opaque: yes.

Minimum size with explicit coordinates: `w >= 80` and `h >= 60` are safe. A smaller keyboard still gives valid SVG, but its keys are mis-sized and overlap.

```wf
kbd
```

### `l`

`l x1 y1 x2 y2` : line from point 1 to point 2. The label is ignored. Direction is kept.

Parts: no. Flags: `.d`. Docks: no. Opaque: no.

```wf
l 10 10 200 10 .d
```

### `list`

`list x1 y1 x2 y2 [row | row ...]` : list of rows of equal height `h / rows`. Row count = number of parts, or `.nN` (default 4) when the label is empty. Each row: 14 px text at `x1+14`, a right chevron at `x2-16`, a bottom separator. An empty label shows grey placeholder lines in the rows. `.nN` is ignored when there is a label; `.n0` with an empty label draws no rows.

Parts: yes (an active part is bold, with the selection fill). Flags: `.nN` (plain `.N` warns `use .nN`), `.x` (no right chevron; nothing else changes). Docks: no. Opaque: no.

```wf
list 10 10 300 190 Inbox | *Sent | Drafts
list 10 200 300 380 .n3
list 10 390 300 470 Name | Email | Phone .x
```

### `menu`

`menu x1 y1 x2 y2 item | *item | - | item` : dropdown or context menu panel: rounded box (radius default 1.5 x the style radius), surface fill, outline. One row per part, all of equal height `h / rows`, 14 px text at `x1+14`, centred vertically. No chevrons. A part that is exactly `-` is a divider: a thin line between the neighbouring rows; it takes no row height (a divider at the start or end, or a second one in a row, draws nothing). The active part (`*item`) is bold and has the selection fill behind its row ([7.1](#71-colour-roles)), like `side`. An empty label shows `.nN` placeholder rows (default 4). It is an overlay: draw it after the content it covers, it never gives `overlap` or `hidden` findings.

Parts: yes (an active part is bold, with the selection fill). Flags: `.rN`, `.nN` (only when the label is empty; plain `.N` warns `use .nN`), `.zN`, colour flags. Docks: no. Opaque: yes.

```wf
menu 10 10 170 150 Profile | *Settings | - | Sign out
menu 180 10 280 110 .n3
```

### `modal`

`modal [x1 y1 x2 y2] title | body | button | button ...` : dialog. Part 1: title (17 px, bold, centred). Part 2: body (13 px, muted, one line); empty or missing: grey placeholder lines. Parts 3 and up: buttons in a 46 px row at the bottom, equal width, ink text; the active button (`*`) gets the selection fill ([7.1](#71-colour-roles)) and bold text. Radius default 2 x the style radius.

Parts: yes (`*` is removed from title and body without effect). Flags: `.rN`. Docks: yes, centred, `w = min(W-48, 340)`, `h = 190` ([5.3](#53-docking)). Opaque: yes.

```wf
modal Delete item? | This cannot be undone. | Cancel | *Delete
```

### `n`

`n x y label` : note or annotation. Default nominal size 12, always drawn in ink. `y` is the top of the text line.

Parts: no. Flags: `.b`, `.c`, `.r`, `.N` (`.m` warns: `n` is always drawn in ink). Docks: no. Opaque: no.

```wf
n 20 20 A note in ink
```

### `nav`

`nav [title | back | action]` : navigation bar, 52 px, surface fill, bottom border. Part 1: title, centred, bold, 16 px. Part 2: back label with a left chevron (drawn by the command: write `Back`, not `< Back`), in ink. Part 3: right action, in ink. Empty parts are skipped.

Parts: yes (`*` is removed without effect). Flags: none. Docks: yes, `0, top, W, top+52`. Opaque: yes.

```wf
nav Settings | Back | Done
```

### `o`

`o x1 y1 x2 y2 [label]` : ellipse inscribed in the rectangle. The label is centred, bold, size `min(14, 0.4 * h)`.

Parts: no. Flags: `.f` strong fill. Docks: no. Opaque: only with `.f`.

```wf
o 10 10 60 60 Ring .f
```

### `p`

`p x1 y1 x2 y2` : paragraph placeholder of grey lines. Line gap = `max(9, 13 * font factor)`. Line count = `max(1, floor(h / gap))`. The last line is 60% wide if there is more than one line. The label is ignored.

Parts: no. Flags: none. Docks: no. Opaque: no.

```wf
p 10 10 200 80
```

### Presets

`phone` `tablet` `desktop` `laptop` `watch` `square` : set the canvas size. The rest of the statement is ignored.

| Preset | W x H |
|---|---|
| `phone` | 390 x 844 |
| `tablet` | 820 x 1180 |
| `desktop` | 1440 x 900 |
| `laptop` | 1280 x 800 |
| `watch` | 198 x 242 |
| `square` | 600 x 600 |

```wf
tablet
```

### `prog`

`prog x1 y1 x2 y2` : progress bar. A pill filling the whole rectangle height: strong track, ink fill to `.pN` percent (default 50; `.p0` is 0 percent). The label is ignored.

Parts: no. Flags: `.pN` (plain `.N` warns `use .pN`). Docks: no. Opaque: yes.

```wf
prog 10 10 300 20 .p70
```

### `radio`

`radio x1 y1 x2 y2 [label]` : like `chk`, but a circle of diameter `min(h, 18)` with a dot in ink when on.

Parts: no (only the leading `*` counts). Flags: `.on`. Docks: no. Opaque: no.

```wf
radio 10 10 200 40 Option .on
```

### `s`

`s W H` : sets the canvas size. Two numbers (decimals and negatives parse, then clamp, [4.1](#41-size)). With fewer than 2 numbers it warns `needs W H` and is ignored. Creates no item.

```wf
s 400 300
```

### `search`

`search x1 y1 x2 y2 [label]` : pill field (radius h/2) with a magnifier icon. The muted 14 px label starts at `x1 + h/2 + 18`; an empty label shows `Search`.

Parts: no. Flags: none. Docks: no. Opaque: no.

```wf
search 10 10 300 50
```

### `seg`

`seg x1 y1 x2 y2 A | *B | C` : segmented control: equal columns, one per part, 13 px labels centred. The active part is filled with ink. No parts: only the outline is drawn.

Parts: yes. Flags: `.rN`. Docks: no. Opaque: no (the active segment is filled).

```wf
seg 10 10 300 44 Day | *Week | Month
```

### `sel`

`sel x1 y1 x2 y2 [label]` : dropdown. An outline, the 14 px label at the left (`x1+12`), a down chevron at the right.

Parts: no. Flags: `.rN`. Docks: no. Opaque: no.

```wf
sel 10 10 200 50 Country
```

### `sheet`

`sheet [x1 y1 x2 y2] [title]` : bottom sheet with a grab handle. Surface fill, default radius 16. The title is centred, bold, 16 px. The rectangle is drawn 20 px taller than `y2` (clipped by the canvas).

Parts: no. Flags: `.rN`. Docks: yes, `0, 0.55*H, W, H`. Opaque: yes. Items that should appear inside the sheet are written after it ([10.4](#104-dialog-and-sheet-over-a-page)).

```wf
sheet Share
```

### `side`

`side x1 y1 x2 y2 item | *item ...` : sidebar panel with a right border. One 40 px row per part, starting at `y1 + 12`, each with a small square icon and a 13 px label. The active row is highlighted with the selection fill ([7.1](#71-colour-roles)), with bold text. It does not dock: coordinates are required.

Parts: yes. Flags: none. Docks: no. Opaque: yes.

```wf
side 0 0 200 300 Home | *Reports | Admin
```

### `slider`

`slider x1 y1 x2 y2` : track at the vertical centre, handle (radius 8) at `.pN` percent of the width (default 50; `.p0` is 0 percent). Use a height of at least 16. The label is ignored.

Parts: no. Flags: `.pN` (plain `.N` warns `use .pN`). Docks: no. Opaque: no.

```wf
slider 10 10 300 30 .p30
```

### `status`

`status [label]` : phone status bar. The label (default `9:41`, bold, 13 px) at `x1+24`, battery and signal icons at the right. No background fill.

Parts: no. Flags: none. Docks: yes, `0, top, W, top+44`. Opaque: no.

```wf
status 10:30
```

### `style`

`style NAME` : chooses a style ([7.4](#74-choosing-a-style)). The value is the raw rest of the statement, trimmed, case-sensitive. An unknown name warns and is ignored. Creates no item.

```wf
style sketch
b 20 20 200 80 Sketch
```

### `t`

`t x y label` : text, one line. Default nominal size 15, ink colour. `y` is the TOP of the text line: the line is centred at `y + size * font factor / 2`. An empty label draws nothing. In `blocks` text is a bar; in `blueprint` it is upper-cased.

Parts: no (`|` is drawn). Flags: `.b` bold, `.c` centre anchor, `.r` right anchor, `.m` muted, `.N` size. Docks: no. Opaque: no.

```wf
t 20 20 Body text
t 280 50 Right aligned .r
t 150 80 Centred and bold .c .b
```

### `table`

`table x1 y1 x2 y2 [col | col ...]` : table. A header row with the part labels (bold 12 px; default 3 columns when there is no label) and `.nN` body rows (default 4, 0 to 1000), so row height = `h / (N + 1)`. `.n0` draws the header row only. Body cells are grey bars of random length (seeded, [12.3](#123-determinism-and-seed)): body cells cannot hold text from the label. Put text with separate `t` statements.

Parts: yes (`*` is removed without effect). Flags: `.nN` (plain `.N` warns `use .nN`). Docks: no. Opaque: no (the header row is filled).

```wf
table 10 10 300 160 Name | Role | Team .n3
```

### `tabs`

`tabs [tab | *tab ...]` : tab bar, 72 px, surface fill, top border. Equal columns, each with a rounded square icon and a 10.5 px label. The active tab has an ink-filled icon box and bold text.

Parts: yes. Flags: none. Docks: yes, `0, bot-72, W, bot`. Opaque: yes.

```wf
tabs Home | *Search | Me
```

### `tip`

`tip x1 y1 x2 y2 text` : tooltip. A bubble `y1 .. y2-7` (radius 4, ink fill) with a 13 px single-line label centred in the background colour (button text colour with a colour flag), and a small pointer triangle on its bottom edge, centred, with the tip at `y2`. The pointer is always bottom-centre: put the `tip` box above what it explains. It is an overlay: it never gives `overlap` or `hidden` findings.

Parts: no (`|` is drawn). Flags: `.zN`, colour flags (the bubble colour); `.rN` and the other flags warn `has no effect`. Docks: no. Opaque: yes.

```wf
tip 40 10 160 50 Save your work
btn 50 54 150 94 Save
```

### `toast`

`toast [x1 y1 x2 y2] [label]` : dark pill (ink fill) with a 13 px label in the background colour (button text colour with a colour flag).

Parts: no. Flags: none. Docks: yes, 44 px high, `y1 = bot-60`, `y2 = bot-16`, `w = min(W-64, 320)`. Opaque: yes.

```wf
toast Saved
```

### `tog`

`tog x1 y1 x2 y2 [label]` : switch. A 38 x 22 switch at the RIGHT edge (`x2`), the 14 px label at the left edge (`x1`). On when `.on` is given or the label starts with `*`.

Alias: `toggle`. Parts: no (only the leading `*` counts). Flags: `.on`. Docks: no. Opaque: yes (the switch track).

```wf
tog 10 10 300 40 Notifications .on
```

### `use`

`use PATH` : includes another file at this point ([6.10](#610-includes-use)). `PATH` is the trimmed rest of the statement; one pair of double quotes is removed. Creates no item itself. The included statements are spliced in; their canvas statements are ignored and their `z` stays local. Only `.wf` files are included; cycles, nesting over 16, unreadable files, other extensions and a missing path warn and are skipped. Needs files: the playground skips it with a warning.

Parts: no. Flags: none. Docks: no. Opaque: no.

```text
use parts/header.wf
```

### `video`

`video x1 y1 x2 y2` : like `i`, plus a play button (circle with triangle) at the centre. The label is ignored. In `blocks`: a filled block with the play button, no diagonals.

Parts: no. Flags: `.f`, `.o`, `.d`, `.rN`. Docks: no. Opaque: only with a fill flag ([8.2](#82-opaque-and-transparent-components)).

```wf
video 10 10 200 120
```

### `WxH`

`390x844` : sets the canvas size. `W` and `H` are digits only: no decimals, no spaces. Case-insensitive (`400X300`). The sides and the area are clamped with a warning ([4.1](#41-size)). The rest of the statement is ignored.

```wf
400x300
```

### `z`

`z N` : sets the layer of all following items ([8.1](#81-paint-order)). Decimals and negatives are allowed, clamped to -1,000,000 .. 1,000,000 (warning). With no number it warns `needs a layer number; using 0` and resets to 0. Creates no item.

```wf
z 1
t 20 20 Painted after layer 0
z 0
b 10 10 200 80 Painted first
```

---

## 10. Recipes

Every example below renders without warnings. The numbers were checked by rendering the PNG.

### 10.1 Text fitting

Text is not measured ([3](#3-rules-that-bite)). Widths below are measured on PNG output of the CLI (embedded fonts) at the default sizes.

Width per character as a fraction of the nominal size N (the font factor is already inside the numbers). Typical means mixed-case English words.

| Style | Typical | ALL CAPS | Digits |
|---|---|---|---|
| `clean`, `dark`, `spec` (plain) | 0.45 | 0.61 | 0.54 |
| `bold` (plain, bold weight) | 0.53 | 0.67 | 0.58 |
| `sketch` (hand-drawn) | 0.42 | 0.51 | 0.47 |
| `drawn` (hand-drawn) | 0.48 | 0.60 | 0.46 |
| `notebook` (hand-drawn) | 0.46 | 0.59 | 0.53 |
| `whiteboard` (hand-drawn) | 0.48 | 0.61 | 0.52 |
| `blueprint`, `terminal` (mono) | 0.49 | 0.49 | 0.49 |
| `blocks` (bars) | 0.50 | 0.50 | 0.50 |

- **Planning rule:** text width = characters x 0.6 x N. It holds for every style and every typical text. For ALL CAPS and digit-heavy text use 0.7 x N. Bold button text is already inside the 0.6.
- Nominal sizes of built-in labels: `b`, `btn`, `in`, `sel`, `chk`, `list`, `card` 14; `chip` 12; `badge` 11; `modal` title 17, body 13; `nav` title 16; `tabs` 10.5; `t` 15; `n` 12; `h` 24.
- Shape width = characters x 0.6 x N + 2 x padding. Padding: 12 for `btn`, `in`, `sel`, `list`, `chip`; 6 for `badge`; 14 for a chat bubble.
- A viewer that renders the SVG with another font can be wider. Keep 10% slack.

Maximum characters per rectangle width, for mixed-case text (planning rule, 12 px padding on each side):

| Rectangle width | N = 12 | N = 14 | N = 15 | N = 18 |
|---|---|---|---|---|
| 60 | 5 | 4 | 4 | 3 |
| 80 | 7 | 6 | 6 | 5 |
| 100 | 10 | 9 | 8 | 7 |
| 120 | 13 | 11 | 10 | 8 |
| 160 | 18 | 16 | 15 | 12 |
| 200 | 24 | 20 | 19 | 16 |
| 280 | 35 | 30 | 28 | 23 |
| 358 | 46 | 39 | 37 | 30 |

For ALL CAPS divide by 1.2. Longer text: break it by hand into several `t` statements, 20 px apart for nominal size 14 (pitch 1.4 x N). To centre a `t` line vertically in a rectangle, use `y = rectangle centre - N x font factor / 2` (for `clean`: centre - 7 for N = 14).

```wf
s 390 330
# bubble width = chars x 0.6 x 14 + 28  (26 chars -> 246)
b 16 16 262 56 .r16
t 28 29 Are we still on for lunch? .14
# 29 chars -> 272, right-aligned to x2 = 374
b 102 66 374 106 .r16 .f
t 116 79 Yes! 12:30 at the usual place .14
# manual line breaks: one t per line, pitch 20; longest line 21 chars -> 204
b 16 116 220 196 .r16
t 28 126 Your parcel has shipped. .14
t 28 146 It should arrive on .14
t 28 166 Thursday before noon. .14
# chip: chars x 0.6 x 12 + 24  (6 chars -> 67)
chip 16 220 84 248 Unread .f
chip 94 220 154 248 Today
# button: chars x 0.6 x 14 + 24  (16 chars -> 158)
btn 16 270 174 314 Mark all as read
```

### 10.2 Safe content area

Phone canvas, 390 x 844 ([5.3](#53-docking)). Content y range between the bars:

| Bars (in this paint order) | Safe y range |
|---|---|
| `status` | 44 to 844 |
| `status`, `nav` | 96 to 844 |
| `status`, `nav`, `tabs` | 96 to 772 |
| `status`, `nav`, `kbd` | 96 to 584 |
| `status`, `nav`, `tabs`, `kbd` | 96 to 512 (`kbd` 512 to 772 sits above `tabs`) |
| `status`, `nav`, `kbd`, `tabs` | 96 to 512, but `tabs` (512 to 584) sits above `kbd` (584 to 844). Leave `tabs` out when the keyboard is open |

Standard margins: 16 px left and right (x from 16 to 374 on a phone), 12 to 16 px between rows of content.

| Component | Height | Why |
|---|---|---|
| `btn`, `in`, `sel` | 44 | touch size; text is centred |
| `search` | 36 to 44 | pill, radius h/2 |
| `list` row | 52 to 60 | list height = rows x row height (5 rows x 56 = 280) |
| `seg` | 32 to 40 | |
| `chip` | 28 to 32 | |
| `badge` | 18 to 22 | 11 px text |
| `tog` | 28 to 44 | switch is 22 high |
| `chk`, `radio` | 24 to 32 | the square is 18 |
| `slider` | 20 to 30 | handle is 16 |
| `prog` | 6 to 12 | fills the whole height |

```wf
phone
status
nav Settings | Back
tabs Home | *Search | Me
# safe content area with status + nav + tabs: y 96 .. 772, margins 16
b 0 96 390 772 .d
in 16 112 374 156 Name
sel 16 168 374 212 Country
list 16 224 374 504 Profile | Privacy | Billing | Help | About
btn 16 520 374 564 Save
tog 16 580 374 608 Notifications .on
prog 16 624 374 634 .p60
t 16 660 Row height 56: 5 rows x 56 = 280 .14
```

### 10.3 Choosing grid divisors

With `g GX GY` one unit is `W / GX` by `H / GY` px ([4.3](#43-grid-units)). Pick `GX = W / cell` and `GY = H / cell` for a round cell size. Fractions are fine.

| Canvas | 10 px cells | 20 px cells | 5 px cells |
|---|---|---|---|
| `phone` 390 x 844 | `g 39 84.4` | `g 19.5 42.2` | `g 78 168.8` |
| `tablet` 820 x 1180 | `g 82 118` | `g 41 59` | `g 164 236` |
| `desktop` 1440 x 900 | `g 144 90` | `g 72 45` | `g 288 180` |
| `laptop` 1280 x 800 | `g 128 80` | `g 64 40` | `g 256 160` |
| `watch` 198 x 242 | `g 19.8 24.2` | `g 9.9 12.1` | `g 39.6 48.4` |
| `square` 600 x 600 | `g 60 60` | `g 30 30` | `g 120 120` |

Text sizes, percentages and counts are not scaled, so only positions are in units. Coordinates are rounded to 0.1 px in the output.

```wf
phone
g 39 84.4
# 1 unit = 10 px: x 1..38 is 10..380, y 8..20 is 80..200
b 1 8 38 20 Card
btn 1 22 38 26 Go
```

### 10.4 Dialog and sheet over a page

Statement order matters: a `blur` or `dim` affects only what is written (and sorted) before it ([8.1](#81-paint-order)). Write the page, then `blur`, then `dim`, then the dialog.

```wf
phone
status
nav Files | | Edit
list 0 96 390 500 Report.pdf | Budget.xlsx | Photos | Notes | Archive | Trash
tabs Files | *Recent | Shared
# order matters: the page first, then blur, then dim, then the dialog
blur 5
dim 40
modal Delete file? | Report.pdf will be removed. | Cancel | *Delete
```

A sheet is drawn over the page the same way. Items that belong inside the sheet are written after it, on the same layer.

```wf
phone
status
nav Photos | | Select
i 16 112 374 400 Photo
t 16 416 Sunset .b
dim
# the sheet is written after dim, so it is not darkened
sheet Share
# content of the sheet: written after it, same layer
btn 16 560 374 604 Copy link
btn 16 620 374 664 Send to a contact .s
btn 16 680 374 724 Cancel .s
```

### 10.5 Several screens in one image

The language has one canvas ([12.5](#125-what-the-language-cannot-do)). Put several screens on a wide canvas. Give `status`, `nav`, `tabs` and `kbd` explicit coordinates (docked bars always span the whole canvas). Use fixed offsets: screen k at `x0 = 20 + 340 * k`, width 300, gutter 40 between screens. Draw each screen outline first with an opaque `b ... .r0 .o`, then its bars. Arrows go in the gutter at the height of the tapped element.

```wf
s 1020 640
# three screens, each 300 x 580, at x0 = 20, 360, 700; top y = 40; gutter x0+300 .. x0+340
n 20 14 1. Inbox
n 360 14 2. Message
n 700 14 3. Reply
# screen 1 (x0 = 20): status 40-84, nav 84-136, tabs 548-620
b 20 40 320 620 .r0 .o
status 20 40 320 84
nav 20 84 320 136 Inbox | | Edit
list 20 136 320 436 Ana | Ben | Cleo | Dan | Eva
tabs 20 548 320 620 Mail | *Chat | Me
# screen 2 (x0 = 360)
b 360 40 660 620 .r0 .o
status 360 40 660 84
nav 360 84 660 136 Ana | Back
p 376 156 644 256
btn 376 276 644 320 Reply
tabs 360 548 660 620 Mail | *Chat | Me
# screen 3 (x0 = 700)
b 700 40 1000 620 .r0 .o
status 700 40 1000 84
nav 700 84 1000 136 Reply | Cancel | Send
in 716 156 984 200 Write a message
kbd 700 360 1000 620
# arrows in the gutters, at the height of the tapped element
a 324 240 356 240 .n
a 664 298 696 298 .n
```

### 10.6 Annotations and error states

- Put markers and notes in a gutter outside the screen (here the right gutter) so they never cover content.
- A numbered marker is an `av` with the number as label (a 24 px disc). With a colour flag the disc takes the colour and the number is drawn in the button text colour ([6.9](#69-colour-flags)). Join it to the element with `a ... .n` that ends at the element edge. Notes are `n` statements.
- Draw annotations last (or on a high layer, `.z9`) so nothing covers them.

Marking an error state ([12.5](#125-what-the-language-cannot-do)): use the colour flags ([6.9](#69-colour-flags)). Draw a dashed outline `b ... .d .red` around the field, a `badge ... .red` with `!` inside it, and a `.red` note below. Colour alone is not enough for people who cannot tell red from green, so keep the dashed outline and the note text. Disabled and selected states are marked with a dashed outline plus a note, `.gray`, `chk .on` or active `*` parts.

```wf
s 640 420
# the screen sits in x 20..340; markers and notes live in the right gutter x 350..620
b 20 20 340 400 .r0
nav 20 20 340 72 Sign up | Back
in 36 96 324 140 Email
# error state: red dashed outline around the field, red note below, red badge at the right
b 32 92 328 144 .d .red
badge 296 108 316 128 ! .red
n 36 148 Enter a valid email address .12 .red
in 36 180 324 224 Password
btn 36 252 324 296 Create account
# markers: numbered discs in the gutter, an arrow from each to the element edge
av 356 107 380 131 1
a 356 119 328 119 .n
av 356 253 380 277 2
a 356 265 324 265 .n
n 392 113 1. Error state: field and message .12
n 392 259 2. Disabled until the form is valid .12
```

### 10.7 Repeated structures

There are no loops or repeat statements: write one statement per cell. Use `g` so that the numbers stay small, and `table` for the skeleton. Day numbers are `t` statements at fractional unit positions (0.15 unit = 9 px); the text size stays in px.

```wf
s 420 360
# 420 / 7 = 60 px columns, 360 / 6 = 60 px rows: one grid unit = one cell
g 7 6
table 0 0 7 6 Mon | Tue | Wed | Thu | Fri | Sat | Sun .n5
t 0.15 1.1 1 .12
t 1.15 1.1 2 .12
t 2.15 1.1 3 .12
t 3.15 1.1 4 .12
t 4.15 1.1 5 .12
t 5.15 1.1 6 .12
t 6.15 1.1 7 .12
t 0.15 2.1 8 .12
t 1.15 2.1 9 .12
# one highlighted cell: a rectangle exactly one cell large
b 3 2 4 3 .d
```

The grey bars in the body cells of a `table` are random filler ([`table`](#table)).

### 10.8 Which component for what

| Need | Use |
|---|---|
| Page title | `h` (or `nav` title on phone) |
| Body text, one line | `t`; several lines: several `t` |
| Paragraph filler | `p` |
| Photo, map, illustration | `i` (with a label), `video` for video |
| Small icon | `ico` (with a name such as `gear` for a real icon) |
| Profile picture | `av` with initials |
| Main action | `btn`; secondary action `btn .s` |
| Single-line input | `in`; dropdown `sel`; search `search` |
| Yes/no | `tog` (settings), `chk` (forms) |
| One of many | `radio`, `seg` (2 to 4 choices) |
| Value in a range | `slider`; progress `prog` |
| Filter or tag | `chip`; count or status dot `badge` |
| Rows that open something | `list` |
| Tabular data | `table` |
| Trend or bars | `chart` |
| Sidebar menu | `side` |
| Product or article tile | `card` |
| Phone chrome | `status`, `nav`, `tabs`, `kbd` |
| Blocking dialog | `modal` (after `dim`) |
| Bottom menu | `sheet` (after `dim`) |
| Short feedback | `toast` |
| Container with a title | `b` plus `t` or `h` above or inside it |
| Callout or comment | `n`, `a .n`, numbered `av` |
| Error, warning or success colour | `.red`, `.orange`, `.green` on text, shapes and controls ([6.9](#69-colour-flags)) |

---

## 11. Warnings and exit codes

### 11.1 Warnings

A warning never stops rendering and never changes the exit code. The `Then` column says what happens to the statement. Warnings go to stderr as rustc-style blocks (see [Check mode](#check-mode)):

```text
warning: -x scale: you entered 99, using 16

warning: needs x y
 --> <input>:4:1
  |
4 | t 10
  | ^^^^ here
```

- A warning with a source position is a block: `warning: MESSAGE`, then `--> FILE:LINE:COLUMN`, the source line and carets under the statement (or the offending part). `LINE` is the 1-based line where the statement starts. An alias is not resolved: `text 5` warns with `text`.
- A warning in an included file ([6.10](#610-includes-use)) names the file in the `-->` line: `--> parts/header.wf:3:1`, and shows that file's line. The `use` warnings above point at the `use` line of the including file.
- A warning without a position (source size, statement count, CLI options, output size, unknown `-s` names) is the plain line `warning: MESSAGE`.
- Order: CLI option warnings, then source size, lexer warnings, parser warnings (source order), then render warnings (paint order). In a style sheet (`-s all`, `-s a,b`) the style-list warnings come first, then the warnings of the first tile only.
- In the messages below, `{what}` is the name of the clamped value, `X` is the value as entered (cut to 24 characters, `...` marks the cut) and `Y` the value used.

| Message | When | Then |
|---|---|---|
| `unterminated quote, closed at end of line` | a line ends in quote mode ([6.1](#61-statements-and-comments)) | statement kept, quote closed |
| `removed N control character(s)` | control characters in a statement | removed |
| `needs x y` | `t`, `n` or `h` with fewer than 2 leading numbers | skipped |
| `needs x1 y1 x2 y2` | box command without 4 numbers and without a docking default ([5.3](#53-docking)) | skipped |
| `has N number(s); 4 are needed for a rectangle, so it is docked and the numbers are label text` | dockable command with 1 to 3 leading numbers | docked, numbers are label |
| `needs W H`, `needs GX GY` | `s` or `g` with fewer than 2 numbers | ignored |
| `needs a layer number; using 0` | `z` with no number | layer reset to 0 |
| `unknown command "OP"` | first word is not a command, alias, preset or `WxH`. `OP` is lowercased and cut to 24 characters | skipped |
| `unknown style "x"; valid: clean, sketch, ...` | `style` statement, `-s` or an entry of an `-s` list with an unknown name | ignored |
| `unknown icon "foo"; known: gear, home, ...` | `ico` with a label that is not one of the 24 icon names ([`ico`](#ico)) | the placeholder shape is drawn |
| `unknown flag ".jpg" on t, kept as label text (write \.jpg to make it plain text)` | flag-shaped word that is not in the vocabulary ([6.5](#65-trailing-flags)) | word and everything left of it stay in the label |
| `flag ".d" has no effect on btn` | known flag the command does not use, also a colour flag on `dim` or `blur` | flag removed |
| `".65" is a text size; use .p65` | plain `.N` on `slider` or `prog` | flag removed, default used |
| `".5" is a text size; use .n5` | plain `.N` on `list`, `table`, `chart` or `menu` | flag removed, default used |
| `no glyph for "☃" (U+2603) in font "Liberation Sans"; it is not drawn` | `wf validate` only ([Check mode](#check-mode)): a character in an item's text that neither the style's font nor any other embedded font has. One warning per distinct character per item. `U+` is the code point, the font is the one the text resolves to | nothing is dropped from the source; the rasteriser draws nothing for it |
| `use needs a file path` | `use` with no path ([6.10](#610-includes-use)) | skipped |
| `use only takes .wf files; "PATH" skipped` | `use` of a path that does not end in `.wf` (any case); the file is not read | skipped |
| `use needs files; not available here` | `use` where files cannot be read (playground, library) | skipped |
| `use: cannot read "PATH": REASON` | the file is missing, a directory or not UTF-8 | skipped |
| `use cycle: a.wf -> b.wf -> a.wf` | the `use` would enter a file that is being read | skipped |
| `use: too deep (more than 16 nested files)` | includes nested over 16 files | skipped |
| `use: more than 256 included files, the rest are skipped` | the 257th inclusion in one run | this and later `use` skipped, one warning |
| `parts: more than 100 parts, the rest are dropped` | label with over 100 parts | extra parts dropped |
| `blur: only the first 8 blur statements are used, this one is ignored` | the 9th and later `blur` | ignored |
| `{what}: you entered X, using Y` | a value outside its range ([11.4](#114-limits)) | Y is used |
| `canvas area: you entered WxH, using WxH2` | canvas area over 16,777,216 px | height reduced |
| `source size: you entered N bytes, using M` | source over 1 MiB | cut at a character boundary |
| `statements: you entered N, using 10000` | over 10,000 statements | the rest ignored |
| `output: SVG is over 16777216 bytes, the items after that are skipped` | SVG of one tile over 16 MiB | later items skipped |
| `styles: you entered N, using 100` | `-s` list with over 100 valid names | extra names dropped |
| `-x scale: you entered X, using Y`, `output pixels: ...`, `--seed: you entered X, using default` | CLI options ([12.2](#122-cli)) | Y used |

`{what}` is one of: `canvas width`, `canvas height`, `coordinate`, `grid GX`, `grid GY`, `layer`, `radius`, `text size`, `percent`, `count`, `dim`, `blur radius`.

```wf warn
phone
btn Go
t 10
frobnicate 1 2
```

### 11.2 Accepted silently

| Input | Result |
|---|---|
| Rest of a preset or `WxH` statement | ignored |
| Label on commands that do not draw it | ignored |
| Empty label | nothing drawn |
| Empty file | empty canvas, exit 0 |
| A flag-like word in the middle of a label (`Save .5 now`) or a word that is not flag-shaped (`.B`, `.2.5`) | stays in the label |
| Duplicate flags of one kind (`.r5 .r9`) | the leftmost wins |
| Zero, negative or huge numbers | accepted when in range, clamped with a warning otherwise ([11.4](#114-limits)) |
| Labels longer than the shape | overflow, no clipping except at the canvas edge |
| With `-f`, extra text arguments on the command line | ignored |

### 11.3 Exit codes

| Code | When |
|---|---|
| 0 | Success, with or without warnings (with `wf validate`: nothing found, no warnings) |
| 1 | `wf: MESSAGE` on stderr, for: a missing option value; `-x` or `--seed` not a number; `--json` or `--items` without `validate`; `--check` (removed, use `wf validate`); `-o` or more than one file with `validate`; an unreadable `-f` file or stdin (including invalid UTF-8); an unwritable output path; a PNG that cannot be made |
| 3 | `wf validate` only: no findings, but warnings |
| 4 | `wf validate` only: findings (overlap, outside, text-overflow, hidden), with or without warnings |

Plain rendering always exits 0 on warnings. `wf validate` exits 0 only when it finds nothing and there are no warnings.

The `.wf` language itself has no errors, only warnings. The SVG is always valid: control characters are removed, sizes are never negative and there is no `NaN` or `inf` in it.

### 11.4 Limits

**Rule:** A value over its limit is clamped, never passed on, and warns `{what}: you entered X, using Y` ([11.1](#111-warnings)). Not-a-number and infinite values and digit runs too long for a number are clamped the same way. The output never has a negative width, height or radius, and never `NaN` or `inf`.

| What | Range / cap | Over the cap |
|---|---|---|
| Source size | 1 MiB (1,048,576 bytes) | cut at a character boundary, warning |
| Statements (all files together, `use` lines not counted) | 10,000 | the rest is ignored, one warning |
| Files nested with `use` | 16 (the top file is not counted) | the `use` is skipped, warning |
| Files included with `use` in one run | 256 | the `use` is skipped, one warning |
| Canvas side `W`, `H` (`WxH`, `s`) | 1 .. 8192 px | clamped, warning |
| Canvas area `W x H` | 16,777,216 px | `H` reduced to `floor(16,777,216 / W)`, warning |
| Coordinates (as written and after grid scaling) | -1,000,000 .. 1,000,000 | clamped, warning |
| Grid divisors `GX`, `GY` | 0 (off), else magnitude 0.01 .. 10,000, sign kept | clamped, warning |
| Layer `z N`, `.zN` | -1,000,000 .. 1,000,000 | clamped, warning |
| Radius `.rN` | 0 .. 1,000,000 (and at most half the box) | clamped, warning |
| Text size `.N` | 1 .. 512 px | clamped, warning (`.0` gives 1) |
| Percent `.pN`, `dim N` | 0 .. 100 | clamped, warning |
| Count `.nN` | 0 .. 1000 | clamped, warning |
| Parts per label (`\|`) | 100 | extra parts dropped, warning |
| Blur radius `blur N` | 0 .. 50 | clamped, warning |
| `blur` statements | 8 | later ones ignored, warning |
| Loop iterations per shape (hatching, placeholder lines, rulers, keys, table cells) | 2,000 | the step is widened to fit, no warning |
| SVG size per rendered tile | 16 MiB | items after the cap are skipped, one warning |
| Styles in an `-s` list | 100 | extra names dropped, warning |
| CLI `-x` scale | 0.05 .. 16 | clamped, warning; `nan` and `inf` use 1 with a warning |
| CLI output pixels (PNG width x height after scaling) | 64,000,000 | scale reduced to fit, warning |
| CLI `--seed` | any finite number | `nan` and `inf` use the default with a warning |

- A zero-size box is drawn at least 1 px in each direction. A `chart` or `kbd` smaller than its parts ([`chart`](#chart), [`kbd`](#kbd)) gives overlapping parts, not invalid SVG.
- `dim` and `blur` take their argument through the same clamp, so `dim -5` gives 0 and `blur 60` gives 50.

---

## 12. Appendix

### 12.1 Grammar

```ebnf
file        = [ bom ] , { line } ;
bom         = U+FEFF ;                          (* removed once *)
line        = { char | escape | quoted | ";" } , line-end ;   (* ";" outside quotes ends a statement *)
line-end    = "\n" | "\r\n" | "\r" ;            (* quote mode ends here *)
escape      = "\" , ( "#" | '"' | ";" | "|" | "*" | "\" ) ;   (* plain text, backslash not drawn *)
quoted      = '"' , { char | escape } , [ '"' ] ;   (* an open quote ends at the line end, with a warning *)
statement   = command , [ ws , rest ] ;
command     = ? 1+ non-whitespace characters, ASCII-lowercased ? ;
rest        = [ numbers ] , [ label ] , { ws , flag } ;
numbers     = number , { sep , number } ;       (* count depends on the command, see 5.1 *)
number      = [ "-" ] , digit , { digit } , [ "." , digit , { digit } ] , number-end ;
number-end  = ? lookahead, not consumed: the next character is whitespace, "," or the end of the statement ? ;
sep         = ( ws , [ "," , [ ws ] ] ) | ( "," , [ ws ] ) ;   (* never empty: a number ends at whitespace, comma or end *)
label       = ? any text; "\" + flag-shaped word is plain text; for list seg side table nav tabs modal parts are separated by an unescaped "|" ? ;
flag        = size | percent | count | radius | layer | named | colour ;
size        = "." , digit , { digit } ;         (* t n h b *)
percent     = ".p" , digit , { digit } ;        (* slider prog *)
count       = ".n" , digit , { digit } ;        (* list table chart menu *)
radius      = ".r" , digit , { digit } ;        (* b i video btn in seg sel card modal sheet menu *)
layer       = ".z" , digit , { digit } ;        (* every command *)
named       = ".b" | ".c" | ".r" | ".m" | ".f" | ".o" | ".d" | ".s" | ".n" | ".on" | ".x" ;
colour      = ".red" | ".green" | ".blue" | ".orange" | ".gray" ;
flag-shape  = "." , { "a".."z" } , { "0".."9" } ;   (* at least one character after "."; a flag-shaped word outside the flag rule stops the scan *)
ws          = ? Unicode whitespace ? ;
```

Comment rule: outside quotes, an unescaped `#` starts a comment (to the end of the line) only (a) at the start of a statement or (b) when whitespace or the end of the line follows it. Otherwise it is text.

Because of `number-end`, `12` is one number (never `1` and `2`), and `10-5`, `1.5.2`, `5.`, `1e2` and `10px` are not numbers: reading stops there and the text becomes the label (or, on a box command, makes the "all four or none" rule drop the numbers).

Decision order for a statement:

1. The command is the first word, ASCII-lowercased, with aliases resolved.
2. It matches `^\d+x\d+$`: set the canvas size (clamped), stop. The rest is ignored.
3. It is a preset name: set the canvas size, stop. The rest is ignored.
4. Read up to N numbers: N = 4 for box commands, 2 for point commands, `g` and `s`, 1 for `dim`, `blur` and `z`, otherwise 0.
0. Before this, `use PATH` statements are replaced by the statements of the file ([6.10](#610-includes-use)); in an included file, `WxH`, presets, `s`, `g` and `style` are skipped.
5. `s`, `g`, `z`, `style`: apply and stop (never create an item). `s` and `g` with fewer than 2 numbers warn. `style` takes the raw rest, trimmed, and warns when the name is unknown.
6. Box command with fewer than 4 numbers: drop the numbers (they become label text); a dockable command with 1 to 3 numbers warns. Point command with fewer than 2: warning, stop.
7. Unknown command: warning, stop.
8. Clamp the numbers ([11.4](#114-limits)). Scan the trailing flags right to left, build the label, create an item. Escapes are removed when the text is drawn.

### 12.2 CLI

```text
wf [TEXT...] [-f FILE] [-s STYLE] [-o OUT] [-x SCALE] [--seed N] [--no-config] [--time] [-V] [-h]
wf validate [FILE] [-f FILE] [-s STYLE] [--no-config] [--json] [--items]
```

| Option | Behaviour |
|---|---|
| input | `-f FILE` if given, else the remaining arguments joined with a space, else stdin. With `-f`, extra text arguments are silently ignored. `use` paths ([6.10](#610-includes-use)) are relative to the directory of the `-f` file, else the working directory |
| `-s STYLE` | a style, a comma list (`sketch,dark`, at most 100 names) or `all` (sheet of every style). Each unknown name warns and is skipped (an empty name too: `-s ,` warns twice). If no valid name is left, one image is rendered the default way (the file's `style`, else `clean`) |
| `-o OUT` | name ends with exactly `.svg` (case-sensitive; `x.SVG` writes a PNG): SVG. Anything else, including `-`: PNG. `-` writes to stdout. Default `wf.png`. Prints the absolute output path to stdout, except for `-o -` |
| `-x SCALE` | PNG pixel scale. Ignored for SVG. Clamped to 0.05 .. 16 with a warning (so 0 and negative values give 0.05). `nan` and `inf` warn and use 1. If the PNG would be over 64,000,000 pixels the scale is reduced to fit, with a warning |
| `--seed N` | seed, see [12.3](#123-determinism-and-seed). `nan` and `inf` warn and use the default |
| `--no-config` | ignore the config file (`config.yaml`); the default style is then the file's `style`, else `clean` |
| `--time` | timings on stderr |
| `validate` | must be the first argument: report problems and write no image, see [Check mode](#check-mode). The one positional argument is the file (like `-f`); without a file the input is stdin. `-o`, or more than one positional, is a usage error (exit 1). `--check` is no longer an option: it is a usage error that points to `wf validate` |
| `--json` | with `validate`: the report as one JSON object. Without `validate`: usage error, exit 1 |
| `--items` | with `validate`: also one line per item before the summary. Without `validate`: usage error, exit 1 |
| `-V`, `--version` | print the version, exit 0 |
| `-h`, `--help` | help, exit 0 |

An argument that is not a known option is text, even if it starts with `-`: `wf -q` is parsed as the statement `-q` (unknown command warning). `-x` and `--seed` accept what Rust parses as a float (`7`, `-1`, `0.5`, `1e3`, `nan`, `inf`); anything else exits 1. Exit codes: [11.3](#113-exit-codes).

#### Check mode

`wf validate` parses and lays out the document and prints a report, so nobody has to look at the image. It uses one style: `-s` (the first valid name of a list, unknown names are warnings; for `all` the file's own). Without `-s` it is the file's `style`, else the config default, else `clean`. `--no-config` skips the config file. Text widths are measured with the embedded fonts (`width: glyphs`). With the embedded fonts, `wf validate` also warns once per distinct character per item that the style's font and every other embedded font lack: `line 3 warning: no glyph for "☃" (U+2603) in font "Liberation Sans"; it is not drawn` (see [11.1](#111-warnings)). No symbol or emoji font is bundled, so such characters are never drawn; nothing is dropped silently. The check is skipped with `width: estimate` (the library without a rasteriser) and in `blocks`, where text is drawn as bars. Whitespace, control characters and characters that are never drawn (variation selectors, zero-width and format characters, soft hyphen) are not checked. Without fonts (the library without a rasteriser) text widths are estimated (`width: estimate`): characters x size x font factor x 0.577 (7.5 px at 13 px), or x 0.5 in `blocks` where text is drawn as bars.

Findings, in source order:

| Kind | When |
|---|---|
| `outside` | an item is partly or fully outside the canvas (`l` and `a` by their bounding box, `t n h` by the text box) |
| `hidden` | a docked bar painted later overlaps an earlier item (positive area) and does not lie inside it. The message gives the covered share: `btn "Save" is 30% hidden under nav`. The pair gets no `overlap` finding. A card that holds the bar is not hidden |
| `overlap` | two box items intersect with positive area and neither holds the other (touching edges and containment are fine). Not reported: `l`, `a`, `t`, `n`, `h`; two items on different layers (`z`, `.zN`): the higher one is drawn over the lower on purpose; overlays (`dim`, `blur`, `modal`, `sheet`, `toast`, `menu`, `tip`, and everything painted after a `dim` or `blur`); two docked bars |
| `text-overflow` | a label is wider than its shape minus the padding `render` uses, each part against its cell for `seg tabs list side table nav modal menu`; a point command that runs past the right edge. More than 1 px counts |

Every warning and every finding is listed as a rustc-style diagnostic (kind and message, `--> file:line:column`, the source line, carets with a label, and a `help` when the fix is obvious), followed by a blank line. Warnings come first, then findings. A normal render prints its warnings the same way on stderr:

```text
warning: unknown command "buton"
 --> <input>:4:3
  |
4 |   buton "Sign in"
  |   ^^^^^ not a known element
  |
  = help: did you mean `button`?
```

The file is `<input>` for text that is not a file. Columns count characters; the carets are padded by display width (tabs are kept, wide characters count 2). Colour is used only when the stream (stdout for `validate`, stderr for a render) is a terminal and `NO_COLOR` is not set. A finding's header starts with its kind (`overlap`, `outside`, `text-overflow`, `hidden`), the carets cover the item's statement, and the label is short (`overlaps `b` at line 9`, `hidden behind `nav` at line 2`, `outside the canvas`, `text does not fit`; for an item in another file ` in parts/header.wf`). Last comes `check: 3 findings (1 overlap, 1 outside, 1 text-overflow, 0 hidden), 2 warnings, 14 items, width: glyphs`. `--items` adds `line 3 btn [16,700,374,748] z0 docked=no` per item (`overlay=yes` is appended for overlays). At most 2,000 findings are listed. The report goes to stdout.

For statements in an included file ([6.10](#610-includes-use)) the `-->` line, every `--items` entry and the JSON name the file (`parts/header.wf line 3 btn [...]`). The label of a finding names the other statement's file when it is a different one. In JSON the objects get `"file"` (and `"other_file"` on a finding) only for an included file; for the top file the keys are absent, so output without includes is unchanged.

JSON (`wf validate --json`):

```text
{"version":1,"style":"clean","canvas":{"w":390,"h":844},"width_method":"glyphs",
 "warnings":[{"line":4,"stmt":"foo","msg":"unknown command \"foo\"","kind":"warning","severity":"warning","column":1,"end_column":4,"source_line":"foo","label":"not a known element","help":null}],
 "items":[{"line":3,"op":"btn","label":"Save","rect":[16,700,374,748],"z":0,"docked":false,"overlay":false}],
 "findings":[{"kind":"overlap","line":12,"stmt":"btn ...","msg":"btn \"Save\" overlaps b \"Card\"","other_line":9,"column":1,"end_column":24,"source_line":"btn 16 700 374 748 Save","label":"overlaps `b` at line 9","help":"move or resize one of them","severity":"warning"}],
 "summary":{"findings":1,"overlap":1,"outside":0,"text-overflow":0,"hidden":0,"warnings":1,"items":14}}
```

`rect` is `[x1,y1,x2,y2]` in canvas pixels inside the frame (before the padding), rounded to 0.1. `other_line` is `null` when there is none. `kind` is `warning` on a warning and `overlap`, `outside`, `text-overflow` or `hidden` on a finding; `severity` is always `warning`. Items are in paint order (layer, then source order); items that could not be placed (missing numbers) are not listed. Exit codes: [11.3](#113-exit-codes).

### 12.3 Determinism and seed

- **Rule:** Same source, style, seed and `wf` version give identical SVG.
- **Rule:** Every item has its own random stream (mulberry32). It is seeded from a stable hash (FNV-1a) of the seed and the item itself: command, numbers, raw label, flags, typed amounts, layer and colour flag. Plus `k`, the number of items painted earlier that are exactly the same (so two identical items still differ).
- So adding or removing an item does not change the strokes of any other item. Changing an item (its text, numbers, flags or layer) changes only that item. Changing `--seed` changes all of them.
- The canvas frame, the rulers and the `spec` labels use no random numbers.
- **Rule:** The default seed is 7. The seed is truncated toward zero and taken modulo 2^32 (negative values wrap: `-1` is `4294967295`). `--seed 0` means 0, not the default. `7.9` is 7, `4294967303` is 7. `nan` and `inf` warn and use the default.
- What uses the streams:
  - Hand-drawn styles (`sketch`, `drawn`, `whiteboard`, `notebook`): the wobble of every line, outline and ellipse, and hatch lines.
  - Every style: the bar heights of `chart` and the cell bar lengths of `table`.
- In the other styles (`clean`, `blueprint`, `dark`, `terminal`, `blocks`, `spec`, `bold`) the seed changes only `chart` and `table`.
- In a sheet each tile uses the same seed.

```wf
s 300 160
chart 10 10 140 150 .n5
table 160 10 290 150 A | B
```

### 12.4 Quirks

Each quirk is described where it applies; this is the index.

| Quirk | Where |
|---|---|
| A `#` before a space starts a comment inside a label; `;` always ends a statement; escape with `\` | [3](#3-rules-that-bite), [6.1](#61-statements-and-comments) |
| A flag-shaped word that is not a flag stops the flag scan and stays in the label (with a warning); four numbers or none | [6.5](#65-trailing-flags), [5.1](#51-box-and-point-commands) |
| `style` takes the raw rest; unknown names warn and are ignored | [7.4](#74-choosing-a-style) |
| Docking follows paint order (layer, then source order), not plain source order | [5.3](#53-docking) |
| `.N` is a text size only; percent is `.pN`, count is `.nN` | [6.7](#67-typed-amounts) |
| A colour flag replaces ink, accent and strong; text on a coloured fill is button text, tracks keep their colour, `chart` tints the other bars | [6.9](#69-colour-flags) |
| `y` of `t`, `n`, `h` is the top of the line | [`t`](#t) |
| `nav` draws its own chevron: `< Back` shows two arrows | [`nav`](#nav) |
| `*` is removed without effect on `nav`, `table`, and on the `modal` title and body | [6.4](#64-parts-and-the-active-marker) |
| `sheet` is drawn 20 px taller than its rectangle | [`sheet`](#sheet) |
| `blur` hides the `blueprint` and `notebook` grid inside the canvas | [`blur`](#blur) |
| `dim 0` is opacity 0, not the default | [`dim`](#dim) |
| `z N` accepts decimals and negatives, `.zN` does not | [8.1](#81-paint-order) |
| `z` without a number warns and resets the layer to 0 | [8.1](#81-paint-order) |
| Only box commands with 4 explicit numbers get a `spec` label | [7.3](#73-style-details) |
| Unknown CLI options become label text; `-f` wins over text arguments | [12.2](#122-cli) |
| `--seed 0` is 0, not the default 7 | [12.3](#123-determinism-and-seed) |
| A chart or keyboard smaller than its parts overlaps instead of failing | [`chart`](#chart), [`kbd`](#kbd) |

### 12.5 What the language cannot do

| Missing | Today's workaround |
|---|---|
| Text wrapping and measuring, bubbles that fit their text | character-count rule and manual `t` lines ([10.1](#101-text-fitting)) |
| Text alignment inside rectangles (`b` always centres) | separate `t` with `.c` or `.r` |
| Error, disabled and selected states | colour flags, dashed outline, badge, note ([10.6](#106-annotations-and-error-states)) |
| Loops, repeated rows, grid rows | one statement per item ([10.7](#107-repeated-structures)) |
| Arbitrary colours (hex) | none: five colour flags `.red .green .blue .orange .gray`, shades fixed per style ([6.9](#69-colour-flags)) |
| Different colours for fill and text of one item | two items: a shape and a `t` over it |
| Several screens (frames) on one canvas with docked bars | explicit coordinates ([10.5](#105-several-screens-in-one-image)) |
| Icons and callout pins | `ico` placeholder, numbered `av` ([10.6](#106-annotations-and-error-states)) |
| Labels on arrows | a separate `n` or `t` next to the arrow |
| Custom styles, fonts | none |

### 12.6 Version

This document describes `wf` 0.1.0 (`wf-core` 0.1.0, `wf-cli` 0.1.0), as implemented on the `lang-fixes` branch (language fixes: escapes, warnings with line numbers, typed amounts, colour flags, limits, per-item wobble). The language has no version marker inside a file. Behaviour changes update this document in the same change.
