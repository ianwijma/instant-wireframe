# The `.wf` language

Specification of the `.wf` wireframe language, as implemented by `wf` 0.1.0.

- Source of truth: `crates/wf-core/src/{parser,render,style}.rs` and `crates/wf-cli/src/main.rs`.
- `explore/wf.js` (the JavaScript prototype) has the same parser and renderer logic.
- Every `wf` example below is rendered by `scripts/check-spec.sh`. Blocks tagged `wf warn` are expected to print a warning.

How to read this document:

- **Rule** marks a normative statement. The implementation does exactly this.
- "Silently" means: no warning, no error, exit code 0.
- Pixels are canvas pixels (1 unit = 1 px unless a grid is set, see section 3).

Contents: 1 Overview, 2 Lexical structure, 3 Canvas, 4 Coordinates, 5 Labels and flags, 6 Commands, 7 Layering, 8 Styles, 9 Errors and warnings, 10 Determinism, 11 Limitations and quirks, 12 Versioning.

---

## 1. Overview

A `.wf` file is a list of statements. Each statement draws one thing (a box, a button, a line of text) or sets a canvas option (size, grid, style, layer). Output is an SVG or PNG wireframe.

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

Run it:

```sh
wf -f screen.wf -o screen.png          # PNG
wf -f screen.wf -s sketch -o screen.svg # SVG, hand-drawn style
```

The CLI is described in section 9.4.

---

## 2. Lexical structure

### 2.1 Statements

- **Rule:** A statement ends at a newline or at `;`. Statements are trimmed. Empty statements are dropped.
- **Rule:** `#` starts a comment that runs to the end of the line. The newline still ends the statement.
- **Rule:** A `"` toggles quote mode. In quote mode `;`, `#` and newlines do NOT end the statement. A newline inside quotes is kept in the statement and later collapses to one space (see 2.3).
- **Rule:** Quote state is per file, not per statement. An unbalanced `"` swallows everything up to the next `"` (or the end of the file).

```wf
# a comment line
phone ; status          # two statements on one line
t 20 100 "a; b # c"     # quotes protect ; and #
```

### 2.2 Tokens

A statement is `op rest`. `op` is the first run of non-whitespace characters. Everything after it is `rest`.

- **Rule:** `op` is lowercased before lookup. Command names, aliases, presets and `WxH` are case-insensitive: `BTN`, `Btn` and `btn` are the same.
- **Rule:** Labels keep their case. Flags are lowercase only (`.B` is not a flag, it stays in the label). Style names are case-sensitive.
- **Rule:** Whitespace is any Unicode whitespace.
- **Rule:** Numbers are `-?digits` with an optional `.digits` part. They must be followed by whitespace, `,` or the end of the statement.

| Input | Number? |
|---|---|
| `10`, `-5`, `0.5`, `12.25` | yes |
| `.5`, `+3`, `5.`, `1e2`, `10px`, `10x` | no |

- **Rule:** Before each number, optional whitespace, one optional `,` and optional whitespace are skipped. So `10 20`, `10,20`, `10, 20`, `10 , 20` and `,10 ,20` all give the same numbers. Two commas in a row (`10,,20`) stop number parsing.

### 2.3 Labels and quoting

- **Rule:** The label is what is left after the numbers and the trailing flags are removed. Runs of whitespace in the label collapse to one space. Leading and trailing whitespace is removed. This also applies inside quotes.
- **Rule:** If the label starts with `"` and ends with `"` and has at least 2 characters, that outer pair is removed. Other quote characters stay in the label.
- Quotes do not escape anything. There is no escape character. Every `"` in the file toggles quote mode, also one in the middle of a label.

### 2.4 Aliases

| Alias | Command | Alias | Command |
|---|---|---|---|
| `box` | `b` | `button` | `btn` |
| `img` | `i` | `avatar` | `av` |
| `text` | `t` | `toggle` | `tog` |
| `line` | `l` | `check` | `chk` |
| `arrow` | `a` | `para` | `p` |
| `note` | `n` | `input` | `in` |

Only these 12 aliases exist. Aliases are resolved after lowercasing. Warnings show the resolved name.

### 2.5 Grammar

```ebnf
file        = { statement } ;                  (* split on newline and ";", see 2.1 *)
statement   = op , [ ws , rest ] ;
op          = ? 1+ non-whitespace characters, lowercased ? ;
rest        = [ numbers ] , [ label ] , { ws , flag } ;
numbers     = number , { sep , number } ;      (* count depends on op, see 4.1 *)
number      = [ "-" ] , digit , { digit } , [ "." , digit , { digit } ] ;
sep         = [ ws ] , [ "," ] , [ ws ] ;
label       = ? any text; parts separated by "|" (see 5.2) ? ;
flag        = "." , { "a".."z" } , { "0".."9" } ;   (* at least one character after "." *)
ws          = ? whitespace ? ;
```

Decision order for a statement, in this order:

1. `op` matches `^\d+x\d+$` : set canvas size, stop. Rest is ignored.
2. `op` is a preset name: set canvas size, stop. Rest is ignored.
3. Read up to N numbers (N = 4 for boxes, 2 for points/`g`/`s`, 1 for `dim`/`blur`/`z`, else 0).
4. `s`, `g`, `z`, `style`: apply and stop (never create an item).
5. Box with fewer than 4 numbers: drop the numbers (they become label text). Point with fewer than 2: warning, stop.
6. Unknown `op`: warning, stop.
7. Strip trailing flags, build the label, create an item.

---

## 3. Canvas

### 3.1 Size

Default canvas: 390 x 844 (same as `phone`). Last size statement wins.

| Statement | Effect |
|---|---|
| `WxH` | `W`, `H` are digits only (`390x844`). No decimals, no spaces. |
| `s W H` | Two numbers (decimals and negatives parse). With fewer than 2 numbers: silently ignored. |
| preset | See table. |

| Preset | W x H |
|---|---|
| `phone` | 390 x 844 |
| `tablet` | 820 x 1180 |
| `desktop` | 1440 x 900 |
| `laptop` | 1280 x 800 |
| `watch` | 198 x 242 |
| `square` | 600 x 600 |

```wf
desktop
# later size statements override earlier ones
400x300
s 400 260
```

### 3.2 Padding and frame

- **Rule:** The image is the canvas plus a padding on all four sides. Padding is 20 px, or 38 px in the `spec` style. Image size = `W + 2*pad` by `H + 2*pad`.
- **Rule:** The canvas origin is the top-left corner of the canvas, at `(pad, pad)` in the image. x grows right, y grows down. Items are clipped to the canvas rectangle, which has rounded corners (radius = 2 x the style's default radius).
- **Rule:** A frame (rounded rectangle outline, stroke = style ink, width `max(1, style stroke)`) is drawn on top of all items. The `blocks` style has no frame.
- The image background is the style background colour. The frame, `spec` annotations and rulers are drawn outside the dim/blur layer (section 7).
- `-x` (CLI) only scales PNG output. SVG `width`/`height` are not scaled by the CLI.

### 3.3 Grid units

`g GX GY` divides the canvas into `GX` by `GY` cells.

- **Rule:** x coordinates are multiplied by `W / GX`, y coordinates by `H / GY`. If `GX` (or `GY`) is 0 or never set, that axis has factor 1.
- **Rule:** `g` needs both numbers; otherwise it is silently ignored. The last valid `g` wins, wherever it appears in the file (it applies to all items, also earlier ones).
- **Rule:** Grid units scale ONLY the explicit coordinates of boxes and points (`x1 y1 x2 y2`, `x y`).

Not scaled by the grid:

| Not scaled | Example |
|---|---|
| Text size, `.NUM` flags | `t 2 2 Hi .20` is always 20 px |
| Radius `.rN` and style radius | |
| Internal paddings, icon sizes, stroke widths | |
| Docked and default rectangles | `status`, `nav`, `tabs`, `kbd`, `sheet`, `modal`, `toast` without coordinates |
| Canvas size, `dim` and `blur` arguments, `z` | |

```wf
phone
g 39 84.4
b 2 8 37 20 Card on a 39 x 84.4 grid
btn 2 70 37 76 Go
t 3 22 Grid text stays 15 px
```

---

## 4. Coordinates

### 4.1 Boxes, points, and the "all four or none" rule

| Kind | Numbers | Commands |
|---|---|---|
| Box | `x1 y1 x2 y2` | `b i o av p l a btn in search chk radio tog slider prog list card video seg sel chip badge modal sheet toast table side ico chart kbd nav tabs status` |
| Point | `x y` | `t n h` |
| Other | see section 6.1 | `g s z dim blur style` |

- **Rule:** Numbers are read greedily from the start of `rest`, up to the count the command wants. Reading stops at the first non-number.
- **Rule (all four or none):** A box command with exactly 4 leading numbers uses them. With 0, 1, 2 or 3 leading numbers, none are used. The numbers are put back and become part of the label.
- **Rule:** A box command with no coordinates is docked if it has a default rectangle (4.3). Otherwise it is skipped with a warning (section 9).
- **Rule:** A point command with fewer than 2 numbers is skipped with a warning.
- **Rule:** A fifth number is label text: `btn 0 0 100 40 5 stars` has label `5 stars`.

### 4.2 Corner order

- **Rule:** For all boxes except `l` and `a`, corners are normalised: if `x1 > x2` they are swapped, same for y. `b 100 50 0 0` equals `b 0 0 100 50`.
- **Rule:** `l` and `a` keep their direction. The arrowhead of `a` is at `(x2, y2)`.
- Zero and negative sizes are accepted. Zero-size boxes draw degenerate shapes.

### 4.3 Docking (box commands without coordinates)

Docking happens at render time. Cursors `top` (starts 0) and `bot` (starts at canvas height) track the used space.

| Command | Default rectangle `x1 y1 x2 y2` | Cursor effect |
|---|---|---|
| `status` | `0, top, W, top+44` | `top += 44` |
| `nav` | `0, top, W, top+52` | `top += 52` |
| `tabs` | `0, bot-72, W, bot` | `bot -= 72` |
| `kbd` | `0, bot-260, W, bot` | `bot -= 260` |
| `sheet` | `0, 0.55*H, W, H` (drawn to `H+20`) | none |
| `modal` | `w=min(W-48, 340)`, `h=190`, centred: `((W-w)/2, (H-h)/2, (W+w)/2, (H+h)/2)` | none |
| `toast` | `w=min(W-64, 320)`, centred, `y1 = bot-60`, `y2 = bot-16` | none |

- **Rule:** Docking order is paint order (section 7), not source order. A `z` or `.zN` change can change which `nav` gets which slot.
- **Rule:** `toast` sits above the current `bot`, so it moves up if `tabs`/`kbd` were painted before it.
- **Rule:** An explicit-coordinates command never moves the cursors.
- **Rule:** Docked rectangles use canvas pixels, never grid units.
- **Rule:** Only the 7 commands above dock. `list`, `search`, `btn` and all others without 4 numbers produce a warning.
- The `spec` style draws a size label only on boxes with explicit coordinates.

```wf
phone
status
nav Title | Back | Edit
tabs Home | *Search | Me
toast Saved
```

### 4.4 Labels that start with a number

Numbers at the start of `rest` are always tried as coordinates first.

| Statement | Result |
|---|---|
| `nav 2024 Report` | 1 number, not 4: docked `nav`, label `2024 Report` |
| `btn 0 0 100 40 5 stars` | box, label `5 stars` |
| `t 10 20 30 Hi` | point `(10,20)`, label `30 Hi` |
| `t 10 20 5` | point `(10,20)`, label `5` |
| `nav 1 2 3 4` | box `1 2 3 4`, no label |
| `status 9:41` | docked, label `9:41` (`9:41` is not a number) |

**Rule:** To make a label start with four numbers on a dockable command, put a non-number first or use explicit coordinates. A typo in the coordinates of a dockable command (for example 3 numbers) silently docks the command and puts the numbers in the label.

```wf
phone
nav 2024 Report
t 20 100 30 days left
```

---

## 5. Labels, parts, flags

### 5.1 Label

The label is the text of the statement after coordinates and trailing flags (2.3). Each command decides if and where the label is drawn. An empty label draws no text and is never a warning.

### 5.2 Parts (`|`) and the active marker (`*`)

- **Rule:** For every command, the label is split at every `|`. Each part is trimmed. An empty label has no parts. A trailing or doubled `|` creates an empty part (`A|B|` has 3 parts).
- **Rule:** A part that starts with `*` is active. One leading `*` is removed from the part text. The text is not trimmed again: `* hi` gives ` hi`.
- Commands that use parts: `list seg modal side table nav tabs`. Other commands ignore `|` and draw it as text.
- Commands that use only the `*` prefix of the whole label: `chk radio tog` (see 6.4). `*` has no meaning on other commands and is drawn as text.

Effect of an active part:

| Command | Active part effect |
|---|---|
| `list` | row text is bold |
| `seg` | segment filled with accent colour, text in button-text colour, bold |
| `side` | row highlighted, icon and text in accent colour, bold |
| `tabs` | icon and text in accent colour, bold |
| `modal` | bold text, only on parts 3 and up (buttons) |
| `nav`, `table` | the `*` is removed, nothing else changes |

### 5.3 Trailing flags

- **Rule:** The statement is split into words (whitespace-separated). Words are removed from the END while they match `^\.[a-z]*\d*$` with at least one character after the dot. Removal stops at the first word that does not match.
- **Rule:** A flag is only a flag at the end. `Save .5 now` keeps `.5` in the label. A flag inside a quoted label stays in the label only if the quote closes after it (`"Hi .5"`). `"Hi" .5` has the flag `.5`.
- **Rule:** Each removed word is classified in this order:

| Form | Class | Meaning |
|---|---|---|
| `.zN` (`z` + digits) | z flag | item layer = N (section 7) |
| `.rN` (`r` + digits) | radius flag | corner radius N px |
| `.N` (digits only) | numeric flag | command specific value N (5.5) |
| anything else, e.g. `.b`, `.on` | named flag | set of names, see 5.4 |

- **Rule:** If a class appears more than once, the leftmost occurrence wins (words are removed right to left, later removals overwrite).
- **Rule:** Unknown named flags are silently ignored, but they are still removed from the label. `.zero`, `.r` and `.z` (no digits) are named flags, not z/radius.
- Flags cannot be negative or decimal: `.z-1` and `.2.5` are not flags and stay in the label.

### 5.4 Named flags

| Flag | Commands | Effect |
|---|---|---|
| `.b` | `t n h` | bold text (`h` is always bold) |
| `.c` | `t n h` | centre anchor (the x is the text centre) |
| `.r` | `t n h` | right anchor (x is the text end). `.c` wins over `.r` |
| `.m` | `t h` | muted colour. Ignored by `n` (always accent) |
| `.f` | `b i video o chip` | fill with the style's "strong" colour |
| `.o` | `b i video` | fill with the surface colour, solid (opaque). In hand-drawn styles `.f` is hatching, `.o` is solid |
| `.d` | `b i video l a` | dashed stroke (`6 4`) |
| `.s` | `btn` | secondary button: accent outline, accent text, no fill |
| `.n` | `a` | arrow in the accent colour |
| `.on` | `chk radio tog` | switched on (same as a `*` label prefix) |

`av` always has the strong fill. `.d` on `o`, `av`, `btn` and others is ignored.

### 5.5 Numeric flag `.N`

| Command | Meaning of `.N` | Default |
|---|---|---|
| `t n h` | font size in px (before the style font factor) | `t` 15, `n` 12, `h` 24 |
| `slider` | handle position, percent of width | 50 |
| `prog` | filled part, percent of width | 50 |
| `list` | number of rows, only when the label is empty | 4 |
| `table` | number of body rows (a header row is added) | 4 |
| `chart` | number of bars | 6 |

- **Rule:** `.0` means "default" for every command (a value of 0 is treated as not set).
- Percent values are not clamped (`.150` draws past the end). Counts have no upper limit (see 11).
- All other commands ignore `.N`.

### 5.6 Radius flag `.rN`

- **Rule:** `.rN` sets the corner radius in px on: `b i video btn in seg sel card modal sheet`. All other commands ignore it.
- **Rule:** The radius is clamped to `[0, min(w, h)/2]`. `.r0` gives square corners.
- Without `.rN`: `b i video btn in seg sel` use the style radius, `card` 1.5 x, `modal` 2 x, `sheet` 16.

### 5.7 z flag `.zN`

`.zN` puts one item on layer N. See section 7.

```wf
phone
b 20 20 200 80 Dashed .d
b 20 100 200 160 Filled .f
btn 20 180 200 224 Secondary .s
btn 20 240 200 284 Square .r0
slider 20 310 200 330 .30
t 20 350 Big and centred .c .24
```

---

## 6. Command reference

### 6.1 Canvas and settings commands

None of these draws a label. `s`, `g`, `z`, `style` and the size statements only set state; `dim` and `blur` draw a full-canvas layer.

| Command | Syntax | Notes |
|---|---|---|
| presets | `phone` `tablet` `desktop` `laptop` `watch` `square` | Set size. Rest of the statement ignored |
| `WxH` | `390x844` | Set size. Digits only |
| `s` | `s W H` | Set size. Needs 2 numbers, else silently ignored |
| `g` | `g GX GY` | Grid units (3.3). Needs 2 numbers, else silently ignored |
| `style` | `style NAME` | Choose a style (section 8). The value is the rest of the statement, trimmed, case-sensitive |
| `z` | `z N` | Set the layer for all following items (section 7). No number = reset to 0 |
| `dim` | `dim [PERCENT]` | Draw a black overlay (section 7) |
| `blur` | `blur [RADIUS]` | Blur everything painted so far (section 7) |

`dim` and `blur` create an item, so they take `.zN` and take part in sorting. Their label is ignored.

```wf
square
g 60 60
style dark
z 0
b 5 5 55 55 Card
dim 30
modal Title | Body text | Cancel | *OK
```

### 6.2 Shapes

| Command | Syntax | Flags | Notes |
|---|---|---|---|
| `b` | `b x1 y1 x2 y2 [label]` | `.f .o .d .rN` | Rectangle. Label centred, 14 px. No fill unless `.f` (strong) or `.o` (surface) |
| `i` | `i x1 y1 x2 y2 [label]` | `.f .o .d .rN` | Image placeholder: rectangle with two diagonals. A non-empty label is drawn in the centre (13 px, muted) on a background-coloured strip. In `blocks`: filled block, no diagonals, no label |
| `video` | `video x1 y1 x2 y2` | `.f .o .d .rN` | Like `i`, plus a play button (circle with triangle) at the centre. Label ignored |
| `o` | `o x1 y1 x2 y2 [label]` | `.f` | Ellipse inscribed in the box. Label centred, bold, size `min(14, 0.4*h)` |
| `av` | `av x1 y1 x2 y2 [label]` | - | Like `o`, always filled strong. For initials |
| `p` | `p x1 y1 x2 y2` | - | Paragraph placeholder: grey lines. Line gap = `max(9, 13 * font factor)`. Line count = `max(1, floor(h / gap))`. Last line is 60% wide if there is more than one line. Label ignored |
| `l` | `l x1 y1 x2 y2` | `.d` | Line from point 1 to point 2. Label ignored |
| `a` | `a x1 y1 x2 y2` | `.d .n` | Line with an arrowhead (9 px barbs, +/-0.45 rad) at `(x2, y2)`. Label ignored |
| `ico` | `ico x1 y1 x2 y2` | - | Icon placeholder: rounded square (radius 22% of the short side) with a circle (20% of w and h). Label ignored |

```wf
s 400 300
b 10 10 100 60 Box
i 110 10 200 60 Photo
video 210 10 300 60
o 10 70 60 120 Ring .f
av 70 70 120 120 AB
p 130 70 300 120
l 10 140 100 140 .d
a 110 140 200 190 .n
ico 210 130 250 170
```

### 6.3 Text

| Command | Syntax | Default size | Colour | Notes |
|---|---|---|---|---|
| `t` | `t x y label` | 15 | ink | Text. Flags `.b .c .r .m .N` |
| `h` | `h x y label` | 24 | ink, bold | Heading. Flags `.c .r .m .N` (`.b` has no extra effect) |
| `n` | `n x y label` | 12 | accent | Note or annotation. Flags `.b .c .r .N` |

- **Rule:** `y` is the TOP of the text line, not the baseline: the line is centred at `y + size * font factor / 2`.
- **Rule:** The final size is `N * font factor` of the style (section 8).
- Text is one line. There is no wrapping and no width measuring (section 11). An empty label draws nothing.
- In the `blocks` style text is drawn as a rounded bar of width `max(size, chars * size * 0.5)` and height `0.55 * size`. In `blueprint` text is upper-cased.

```wf
s 300 160
h 20 10 Heading
t 20 50 Body text
t 280 50 Right aligned .r
t 150 80 Centred and bold .c .b
n 20 110 A note in the accent colour .12
```

### 6.4 Controls

| Command | Syntax | Flags | Notes |
|---|---|---|---|
| `btn` | `btn x1 y1 x2 y2 label` | `.s .rN` | Solid accent button, bold button-text label. `.s`: outline variant, accent text |
| `in` | `in x1 y1 x2 y2 [placeholder]` | `.rN` | Text field. Label is the muted placeholder, 12 px from the left, vertically centred |
| `search` | `search x1 y1 x2 y2 [label]` | - | Pill field with magnifier icon. Label default `Search` |
| `chk` | `chk x1 y1 x2 y2 [label]` | `.on` | Checkbox, square `min(h, 18)` at the left, vertically centred. On when `.on` or the label starts with `*`. Label at `x1 + size + 9` |
| `radio` | `radio x1 y1 x2 y2 [label]` | `.on` | Like `chk`, circular, dot when on |
| `tog` | `tog x1 y1 x2 y2 [label]` | `.on` | Switch 38 x 22 at the RIGHT edge (`x2`). Label at the left edge. On when `.on` or `*` prefix |
| `slider` | `slider x1 y1 x2 y2` | `.N` | Track at the vertical centre, handle at `.N` percent (default 50). Label ignored |
| `prog` | `prog x1 y1 x2 y2` | `.N` | Progress bar filling the whole box height, `.N` percent (default 50). Label ignored |
| `seg` | `seg x1 y1 x2 y2 A\|*B\|C` | `.rN` | Segmented control: equal columns, one per part. `*` part is filled. No parts: nothing drawn but the outline |
| `sel` | `sel x1 y1 x2 y2 [label]` | `.rN` | Dropdown: outline, label at left, down chevron at right |
| `chip` | `chip x1 y1 x2 y2 [label]` | `.f` | Pill (radius h/2), label centred, 12 px |
| `badge` | `badge x1 y1 x2 y2 [label]` | - | Accent-filled pill, bold label 11 px |

For `chk`, `radio` and `tog` the leading `*` is removed from the label; for other commands `*` is drawn.

```wf
s 400 420
btn 10 10 190 50 Primary
btn 210 10 390 50 Secondary .s
in 10 60 390 100 Email address
search 10 110 390 150
chk 10 160 200 190 *Remember me
radio 10 200 200 230 Option .on
tog 10 240 390 270 Notifications .on
slider 10 280 390 300 .30
prog 10 310 390 322 .70
seg 10 335 390 370 Day | *Week | Month
sel 10 380 190 410 Country
chip 210 380 290 410 Tag .f
badge 300 385 340 405 12
```

### 6.5 Blocks

| Command | Syntax | Flags | Notes |
|---|---|---|---|
| `list` | `list x1 y1 x2 y2 [row \| row ...]` | `.N` | Rows of equal height. Row count = number of parts, or `.N` (default 4) when the label is empty. Each row: text at `x1+14`, right chevron, bottom separator. Empty label: rows show grey placeholder lines |
| `card` | `card x1 y1 x2 y2 [title]` | `.rN` | Card: image area (top 55%, with diagonals), bold title (default `Title`), grey text lines. Opaque. Default radius 1.5 x style radius |
| `table` | `table x1 y1 x2 y2 [col \| col ...]` | `.N` | Header with the part labels (default 3 columns), `.N` body rows (default 4). Body cells are grey bars of random length (seeded, section 10) |
| `chart` | `chart x1 y1 x2 y2` | `.N` | Bar chart, `.N` bars (default 6) with random heights (seeded). The second-last bar uses the accent colour. Axes on the left and bottom. Label ignored |
| `side` | `side x1 y1 x2 y2 item \| *item ...` | - | Sidebar panel with a right border. One 40 px row per part from `y1 + 12`, each with a small square icon. Opaque |
| `kbd` | `kbd [x1 y1 x2 y2]` | - | On-screen keyboard (4 rows). Docked at the bottom, 260 px. Label ignored. Opaque |

```wf
s 400 560
list 10 10 190 130 Inbox | *Sent | Drafts
list 210 10 390 130 .3
card 10 140 190 290 Trip
table 210 140 390 290 Name | Role | Team .3
chart 10 300 190 400 .5
side 210 300 390 400 Home | *Reports | Admin
kbd 0 420 400 560
```

### 6.6 Bars (docked)

| Command | Syntax | Notes |
|---|---|---|
| `status` | `status [label]` | Phone status bar: label (default `9:41`, bold, 13 px) at left, signal and battery icons at right. Docked 44 px at the top. No background fill |
| `nav` | `nav [title \| back \| action]` | Navigation bar, opaque, bottom border. Title (part 1) centred, bold, 16 px. Part 2: back label with a left chevron, accent colour. Part 3: right action, accent colour. Empty parts are skipped. Docked 52 px at the top |
| `tabs` | `tabs [tab \| *tab ...]` | Tab bar, opaque, top border. Equal columns, each with a rounded square icon and a label (10.5 px). Docked 72 px at the bottom |

The chevron of `nav` is drawn by the command: write `Back`, not `< Back`.

```wf
phone
status 10:30
nav Settings | Back | Done
tabs Home | *Search | Me
```

### 6.7 Overlays

All three are opaque and are usually drawn last (or on a higher layer).

| Command | Syntax | Flags | Notes |
|---|---|---|---|
| `modal` | `modal [x1 y1 x2 y2] title \| body \| btn \| btn ...` | `.rN` | Dialog. Part 1: title (17 px, bold, centred). Part 2: body (13 px, muted); empty or missing: grey placeholder lines. Parts 3 and up: buttons in a 46 px row at the bottom, equal width, accent text, `*` = bold. Default radius 2 x. Default rectangle in 4.3 |
| `sheet` | `sheet [x1 y1 x2 y2] [title]` | `.rN` | Bottom sheet with a grab handle. Title centred, bold 16 px. Rectangle is drawn 20 px taller than `y2` (clipped by the canvas). Default radius 16 |
| `toast` | `toast [x1 y1 x2 y2] [label]` | - | Dark pill (style ink fill) with a label in the background colour, 13 px |

```wf
phone
b 20 20 370 300 Content below
dim
modal Delete item? | This cannot be undone. | Cancel | *Delete
toast Deleted
```

### 6.8 Layer commands

`z`, `dim` and `blur` are described in section 7. Syntax summary: `z N`, `dim [PERCENT]`, `blur [RADIUS]`, `.zN` on any item.

---

## 7. Layering

### 7.1 Paint order

- **Rule:** Items are sorted by layer `z` (ascending), then by source order. The sort is stable. Items are painted in that order: later items paint over earlier ones.
- **Rule:** The layer of an item is the value set by the last `z N` statement before it (default 0), unless the item has a `.zN` flag, which overrides it for that item only.
- `z N` takes one number (decimals and negatives allowed: `z -1`, `z 1.5`). `z` with no valid number resets to 0 (`z 5px` also resets).
- `.zN` takes digits only, so layers from flags are integers `>= 0`.
- `dim` and `blur` are items. They have a layer like any other item.
- The grid cursor of docking (4.3) follows this sorted order.

```wf
phone
z 1
t 20 60 Painted second, written first
z 0
b 10 10 380 150 Painted first
btn 20 200 370 244 Top .z5
```

### 7.2 dim

`dim [PERCENT]`: paints a black rectangle over the whole canvas with opacity `PERCENT / 100`.

- **Rule:** It darkens everything painted before it in sorted order. Items after it are not darkened.
- **Rule:** Without a number the opacity is the style default: 0.45 for most styles, 0.55 `blueprint`, 0.6 `dark` and `terminal`. The value is not clamped (`dim 150` gives opacity 1.5, which renders as 1).
- Multiple `dim` statements stack.

### 7.3 blur

`blur [RADIUS]`: blurs everything painted before it in sorted order.

- **Rule:** The argument is the Gaussian standard deviation in px. Default 4. `blur 0` is valid.
- **Rule:** Everything painted so far is wrapped in one group with an opaque background-colour rectangle behind it, and that group is blurred. A second `blur` wraps the first group again (the blur adds up).
- **Rule:** The background grid of `blueprint` and `notebook` is drawn behind the canvas content. The opaque blur background covers it, so the grid is no longer visible inside the canvas after a `blur` (it stays visible in the padding).
- Items after the `blur` are sharp.

```wf
phone
b 20 20 370 200 Background content
i 20 220 370 400
blur 6
dim
modal Sharp dialog | On top of a blurred page | OK
```

### 7.4 Opaque and transparent components

A component is opaque if it paints a fill that hides what is under it. Most outline-only components are transparent: earlier content shows through them.

| Opaque (fill) | Transparent (outline or no fill) |
|---|---|
| `btn` (not `.s`), `badge`, `toast`, `prog`, `card`, `modal`, `sheet`, `side`, `nav`, `tabs`, `kbd`, `av`, `tog` track | `b`, `i`, `video`, `o`, `in`, `search`, `sel`, `seg`, `list`, `table` body, `chk`, `radio`, `slider`, `chart` frame, `chip`, `l`, `a`, `t`, `h`, `n`, `status`, `ico`, `p` |

- `.o` makes `b`, `i`, `video` opaque. `.f` fills with the strong colour; in hand-drawn styles (`sketch`, `drawn`, `notebook`) that fill is hatching and not opaque.
- In the `blocks` style every outline component has a surface fill, so they are opaque.
- To place a transparent component over a busy area, put an opaque `b ... .o` under it.

---

## 8. Styles

### 8.1 What a style controls

Colours (background, surface, ink, strong, muted, accent, button text), stroke width, font family, weight and size factor, hand-drawn wobble (`rough`), double stroking and hatch fills, default corner radius, a background grid, upper-casing, `spec` annotations, "blocks" mode, and the default `dim` opacity. A style never changes the geometry that the file specifies.

| Style | Background | Ink | Accent | Stroke | Font (size factor) | Radius | Wobble | Extras |
|---|---|---|---|---|---|---|---|---|
| `clean` (default) | `#ffffff` | `#2b2f36` | `#2563eb` | 1.5 | sans (1.00) | 6 | none | |
| `sketch` | `#fbf8f1` | `#33312e` | `#e4572e` | 1.6 | Patrick Hand (1.15) | 0 | 1.6 | double stroke, hatch fills |
| `drawn` | `#ffffff` | `#1e1e1e` | `#1971c2` | 1.7 | Indie Flower (1.12) | 9 | 2.1 | double stroke, hatch fills |
| `blueprint` | `#1d4f91` | `#eaf2ff` | `#ffd166` | 1.2 | mono (0.92) | 0 | none | line grid 20 px, UPPER-CASE text, dim 0.55 |
| `dark` | `#15171c` | `#d8dce4` | `#7c9cff` | 1.5 | sans (1.00) | 8 | none | dim 0.6 |
| `whiteboard` | `#fdfdfd` | `#1e3a8a` | `#dc2626` | 3.0 | Permanent Marker (0.95) | 0 | 1.3 | single stroke |
| `notebook` | `#fffef8` | `#55585e` | `#2a6fdb` | 1.1 | Kalam (1.05) | 0 | 1.1 | dot grid 16 px, double stroke, hatch fills |
| `terminal` | `#0b0f0b` | `#39ff7a` | `#39ff7a` | 1.0 | mono (0.92) | 0 | none | dim 0.6 |
| `blocks` | `#eef0f3` | `#9aa1ac` | `#6b7280` | 0 | sans (1.00) | 8 | none | no outlines, no frame, text as bars |
| `spec` | `#ffffff` | `#4b5563` | `#d6249f` | 1.0 | sans (1.00) | 0 | none | rulers, size labels, padding 38 |
| `bold` | `#ffffff` | `#000000` | `#000000` | 3.5 | sans bold (1.08) | 10 | none | |

Other `clean` values: surface `#ffffff`, strong `#e9ecf0`, muted `#a3a9b3`, button text `#ffffff`, dim 0.45. Every style overrides only some of these, the rest are the `clean` values. SVG font names are `Inter`, `Patrick Hand`, `Indie Flower`, `Permanent Marker`, `Kalam`, `Share Tech Mono`, each with a fallback. The CLI embeds the fonts for PNG output.

Details:

- `spec`: boxes with explicit coordinates (not lines, not docked) get a small label `x,y WxH` at their top-left, using rounded canvas pixels. Rulers with ticks every 50 px and numbers every 100 px are drawn above and left of the canvas.
- `blocks`: text becomes grey bars, outlines vanish, shapes get surface fills, `i`/`video`/`card` images are plain blocks.
- `blueprint`: all text is upper-cased.

### 8.2 Choosing a style

Order of precedence, highest first:

1. CLI `-s NAME`.
2. `style NAME` statement (the last one in the file).
3. `clean`.

- **Rule:** The CLI flag wins over the `style` statement.
- **Rule:** `-s all` and `-s a,b,c` render a sheet of tiles. The `style` statement is ignored in a sheet.
- **Rule:** Style names are case-sensitive. An unknown name falls back to `clean` silently, with no warning (also `style` with no name and `-s nosuch`).
- Custom themes are not supported: only the 11 built-in styles exist.

```wf
phone
style blueprint
b 20 20 370 100 Plan
t 20 120 Labels are upper-case here
```

---

## 9. Errors and warnings

### 9.1 Warnings

A warning never stops rendering. The statement that caused it is skipped. Warnings go to stderr as `warning: MESSAGE`, one per line. Parser warnings come first (source order), then renderer warnings (paint order).

| Message | When |
|---|---|
| `"STATEMENT": needs x y` | `t`, `n` or `h` with fewer than 2 leading numbers. `STATEMENT` is the trimmed statement text, flags included |
| `"STATEMENT": unknown command "OP"` | The first word is not a command, alias, preset or `WxH`. `OP` is lowercased |
| `"OP LABEL": needs x1 y1 x2 y2` | A box command without 4 numbers and without a docking default (4.3). `OP` is the resolved name, `LABEL` the label without flags (so `"b ": ...` when empty) |

```wf warn
phone
btn Go
t 10
frobnicate 1 2
```

### 9.2 Accepted silently

| Input | Result |
|---|---|
| `s`, `g` with fewer than 2 numbers | ignored |
| `z` without a number or with junk | layer 0 |
| Unknown flags, flags that a command ignores | ignored |
| Unknown style name | `clean` |
| Rest of a preset or `WxH` statement | ignored |
| Label on commands that do not draw it | ignored |
| Empty label | nothing drawn |
| Empty file | empty canvas, exit 0 |
| Numbers and sizes of any magnitude, zero, or negative | accepted |
| Labels longer than the shape | overflow, no clipping except at the canvas edge |

### 9.3 Exit codes

| Code | When |
|---|---|
| 0 | Success, with or without warnings |
| 1 | CLI usage error or I/O error: missing option value, `-x`/`--seed` not a number, unreadable `-f` file, unreadable stdin, unwritable output, PNG error |

The language has no errors, only warnings. The message of an exit-1 error is `wf: MESSAGE` on stderr.

### 9.4 CLI

```text
wf [TEXT...] [-f FILE] [-s STYLE] [-o OUT] [-x SCALE] [--seed N] [--time] [-h]
```

| Option | Behaviour |
|---|---|
| input | `-f FILE` if given, else the remaining arguments joined with a space, else stdin. With `-f`, extra text arguments are silently ignored |
| `-s STYLE` | a style, a comma list (`sketch,dark`) or `all` (sheet of every style) |
| `-o OUT` | Name ends with `.svg`: SVG. Anything else (including `-`) : PNG. `-` writes to stdout. Default `wf.png`. Prints the absolute output path to stdout, except for `-o -` |
| `-x SCALE` | PNG pixel scale. Ignored for SVG |
| `--seed N` | seed (section 10) |
| `--time` | timings on stderr |
| `-h`, `--help` | help, exit 0 |

An argument that is not a known option is text, even if it starts with `-`: `wf -q` is parsed as the statement `-q` (unknown command warning).

---

## 10. Determinism

- **Rule:** Same source, style, seed and `wf` version give byte-identical SVG.
- The generator is mulberry32. Default seed 7. `--seed N`: the number is truncated to an integer and taken modulo 2^32. `--seed 0` is the same as the default seed 7.
- One generator per image. It is advanced in paint order, so adding, removing or re-layering an item can change the wobble of later items.
- What uses the generator:
  - Hand-drawn styles (`sketch`, `drawn`, `whiteboard`, `notebook`): the wobble of every line, rectangle outline and ellipse, and hatch lines.
  - Every style: the bar heights of `chart` and the cell bar lengths of `table`.
- In the other styles (`clean`, `blueprint`, `dark`, `terminal`, `blocks`, `spec`, `bold`) the seed changes only `chart` and `table`.
- In a sheet each tile uses the same seed.

```wf
s 300 160
chart 10 10 140 150 .5
table 160 10 290 150 A | B
```

---

## 11. Known limitations and quirks

| # | Item |
|---|---|
| 1 | No text measuring. Text is never wrapped, clipped or fitted. Long labels overflow. The only width estimates: `i` label strip (`7.5 * factor` px per UTF-16 unit) and `blocks` text bars (`0.5 * size` per unit) |
| 2 | Labels are one line. `|` is the only structure. A label cannot contain `|` for commands that use parts |
| 3 | Flag ambiguity: a label ending in a flag-like word loses it (`Save .5` is label `Save` + size 5, `Version 1 .final` loses `.final`). Quote the label and put real flags after it: `"Save .5" .f` |
| 4 | Quotes do not escape. A single `"` opens quote mode and swallows `;`, `#` and newlines until the next `"` |
| 5 | "All four or none": a coordinate typo on a dockable command (`nav 0 0 100`) docks the command and moves the numbers into the label. On non-dockable commands it gives a warning |
| 6 | Docking follows paint order, not source order (4.3) |
| 7 | `y` of `t n h` is the top of the line, not the baseline |
| 8 | `.s` is the secondary (outline) button and `.o` means opaque surface fill, not "outlined" |
| 9 | `chk`, `radio`, `tog`: only a `*` at the very start of the label counts: `* hi` is on and the text is ` hi` (with a leading space) |
| 10 | `nav` draws its own back chevron: `< Back` shows two arrows |
| 11 | `*` on `nav`, `table` and on a modal title/body is removed without effect |
| 12 | `--seed 0` equals seed 7 |
| 13 | Unknown style name (flag or statement) is silent and gives `clean`. A `style` statement is ignored when `-s` is set |
| 14 | Unknown CLI options become label text; `-f` silently wins over text arguments |
| 15 | Counts from `.N` (`list`, `table`, `chart`) have no limit. `chart 0 0 100 100 .1000000` writes a 100 MB SVG |
| 16 | `blur` puts an opaque background-colour rectangle under all earlier content, so the `blueprint` and `notebook` grid disappears inside the canvas after a blur |
| 17 | `dim 150` is not clamped (opacity 1.5 is treated as 1 by renderers). Percent flags are not clamped either |
| 18 | `sheet` is drawn 20 px taller than its rectangle, so it overflows the canvas by 20 px (clipped) |
| 19 | The grid affects only explicit coordinates (3.3). Docked defaults, sizes and `.N` are in px |
| 20 | `z` accepts decimals and negatives, `.zN` does not. `.zN` and `z N` use different syntax rules |
| 21 | Warnings in a style sheet (`-s all`) come from the first tile only. They are the same for every tile |
| 22 | `README.md` describes `.s` as "solid button" and `.o` as "outlined"; this document and the code say the opposite (8 above) |
| 23 | Multiple spaces inside a quoted label collapse to one. A label cannot keep double spaces |

---

## 12. Versioning

This document describes `wf` 0.1.0 (`wf-core` 0.1.0, `wf-cli` 0.1.0), as implemented on `main` at commit `88a6349` plus this document. The language has no version marker inside a file. Behaviour changes are expected to update this document in the same change.
