# Command reference

Written from `crates/wf-core/src/parser.rs` and `render.rs`. Every `wf` block below renders with no warnings
(`scripts/check-skill.sh` checks this). All of them in one picture: `../assets/gallery.png`
(source `../examples/gallery.wf`).

![Every widget](../assets/gallery.png)

## Syntax rules

| Rule | Detail |
|---|---|
| Statements | One per line, or separated by `;`. Blank lines are fine. |
| Comments | `#` to end of line. Inside `"quotes"` it is plain text. |
| Command names | Case-insensitive. Long aliases below. |
| Numbers | `12`, `-4`, `7.5`. Spaces or commas between them: `16 100 374 148` or `16,100,374,148`. No `px` suffix. |
| Label | Everything after the numbers, minus trailing flags. Spaces are kept. Wrap in `"..."` to use `;` or `#`. |
| Flags | Trailing words that start with a dot: `.b`, `.o`, `.r8`, `.z3`, `.65`. Read from the end of the line until a word is not a flag. Unknown flags are ignored without a warning. |
| Parts | `A \| B \| C` splits a label into parts (tabs, list rows, modal buttons). A leading `*` marks a part as active/selected. Only some commands read parts (see below); elsewhere `\|` is printed as is. |
| Last word trap | A label that ends in a word like `.com` or `.5` loses that word to the flags. Add a trailing `.b` or similar only if you mean it; otherwise reword. |

Aliases: `box`=b, `img`=i, `text`=t, `line`=l, `arrow`=a, `note`=n, `input`=in, `button`=btn, `avatar`=av, `toggle`=tog, `check`=chk, `para`=p.

## Canvas and setup

| Command | Arguments | Notes |
|---|---|---|
| `phone` | none | 390 x 844 (default if nothing is given) |
| `tablet` | none | 820 x 1180 |
| `desktop` | none | 1440 x 900 |
| `laptop` | none | 1280 x 800 |
| `watch` | none | 198 x 242 |
| `square` | none | 600 x 600 |
| `WxH` | e.g. `360x800` | any size, digits only |
| `s W H` | e.g. `s 300 380` | same as `WxH` |
| `g X Y` | e.g. `g 24 15` | grid: the canvas is X columns by Y rows. Every following **and preceding** coordinate (boxes and text points) is in grid units. Text sizes, docked bars and `.rN` stay in pixels. |
| `style NAME` | e.g. `style sketch` | default style for this file. `-s` on the command line wins. |

The last canvas line wins. A frame with rounded corners is drawn around the canvas and everything is clipped to it.

```wf
watch
t 99 60 Run .c .b
t 99 90 5.2 km .c .24
btn 24 170 174 214 Stop
```

```wf
360x640
g 12 20
b 1 1 11 5 Hero .o
btn 1 17 11 19 Go
```

## Shapes and text

Boxes take `x1 y1 x2 y2` (two opposite corners, either order). Points take `x y`.

| Command | Draws | Flags | Label |
|---|---|---|---|
| `b x1 y1 x2 y2 [label]` | rectangle | `.o` white fill, `.f` grey fill, `.d` dashed, `.rN` corner radius | centred text |
| `i x1 y1 x2 y2 [label]` | image placeholder with a cross | `.f`, `.d`, `.rN` | caption in the middle |
| `video x1 y1 x2 y2` | image placeholder with a play button | `.f`, `.d`, `.rN` | none |
| `o x1 y1 x2 y2 [label]` | ellipse (circle if the box is square) | `.f` grey fill | centred text |
| `av x1 y1 x2 y2 [label]` | avatar circle, grey fill | none | initials, bold |
| `ico x1 y1 x2 y2` | rounded square with a circle, icon stand-in | none | none |
| `l x1 y1 x2 y2` | line from point 1 to point 2 | `.d` dashed | none |
| `a x1 y1 x2 y2` | arrow, head at point 2 | `.d` dashed, `.n` accent colour | none |
| `p x1 y1 x2 y2` | grey text lines filling the box (last line is short) | none | none |
| `t x y text` | text, `y` is the top of the line | `.b` bold, `.m` muted, `.c` centre on x, `.r` end at x, `.NUM` px size (default 15) | the text |
| `h x y text` | heading, bold, default 24 px | `.c`, `.r`, `.m`, `.NUM` | the text |
| `n x y text` | note in the accent colour, default 12 px | `.b`, `.c`, `.r`, `.NUM` | the text |

Text is never wrapped or measured. One `t` is one line. For paragraphs use `p`, or several `t` lines 22 to 26 px apart.

```wf
b 16 100 374 180 Card .o .r12
i 16 200 374 360 Hero image
o 16 380 76 440
av 96 380 156 440 JD
ico 176 380 236 440
l 16 470 374 470 .d
a 16 490 374 490 .n
p 16 510 374 580
h 16 600 Title .20
t 16 640 Body text, 15 px
t 374 640 Right aligned .r .m
n 16 680 Note in the accent colour
```

## Controls

| Command | Draws | Flags and label |
|---|---|---|
| `btn x1 y1 x2 y2 label` | button, solid accent colour | `.s` outlined (secondary), `.rN`. Label centred, bold. |
| `in x1 y1 x2 y2 [placeholder]` | text input | `.rN`. Label is the muted placeholder. |
| `search x1 y1 x2 y2 [placeholder]` | pill search field with magnifier | placeholder defaults to `Search` |
| `sel x1 y1 x2 y2 [value]` | dropdown with chevron | `.rN`. Label is the shown value. |
| `chk x1 y1 x2 y2 label` | checkbox, size min(height, 18) | `.on` or a leading `*` = checked |
| `radio x1 y1 x2 y2 label` | radio button | `.on` or `*` = selected |
| `tog x1 y1 x2 y2 label` | switch on the right edge, label on the left | `.on` or `*` = on |
| `slider x1 y1 x2 y2` | track and knob | `.NUM` = percent filled (default 50) |
| `prog x1 y1 x2 y2` | progress bar, as tall as the box (use 8 to 12) | `.NUM` = percent (default 50) |
| `seg x1 y1 x2 y2 A\|B\|C` | segmented control | `*` marks the selected part |
| `chip x1 y1 x2 y2 label` | pill tag | `.f` grey fill |
| `badge x1 y1 x2 y2 label` | small accent pill with a count | none |
| `kbd [x1 y1 x2 y2]` | on-screen keyboard | docked, see below |

```wf
btn 16 100 374 148 Save
btn 16 160 374 208 Cancel .s
in 16 224 374 268 Email address
search 16 280 374 324
sel 16 336 374 380 Country: Netherlands
chk 16 396 200 418 *Remember me
radio 16 428 200 450 Monthly
tog 16 460 374 492 *Dark mode
slider 16 516 374 536 .30
prog 16 556 374 566 .75
seg 16 586 374 622 *Day|Week|Month
chip 16 640 96 668 Design .f
badge 110 642 140 662 12
```

## Content widgets

| Command | Draws | Flags and label |
|---|---|---|
| `list x1 y1 x2 y2 A\|B\|C` | rows with chevrons, one per part, divided evenly over the height | `*A` = bold row. With no label: `.N` placeholder rows (default 4). |
| `card x1 y1 x2 y2 [title]` | image on top 55 percent, title, text lines | `.rN`. Title defaults to `Title`. |
| `table x1 y1 x2 y2 A\|B\|C` | header row from the parts (3 columns if no label), placeholder body rows | `.N` body rows (default 4). Header height = box height / (N + 1). |
| `chart x1 y1 x2 y2` | bar chart with axes, bar heights are fixed by `--seed`, not data | `.N` bars (default 6) |
| `side x1 y1 x2 y2 A\|B\|C` | sidebar, 40 px per item with an icon square | `*A` = highlighted. **Always needs a box.** |

`list` cannot hold a custom subtitle or avatar. For richer rows draw them yourself (see `../examples/list.wf`).

```wf
list 0 100 390 400 Inbox|*Sent|Drafts|Trash
card 16 420 190 600 Trip photos
card 200 420 374 600 .r0
table 16 620 374 800 Name|Role .3
```

```wf
chart 16 100 374 300 .8
list 16 320 374 560 .3
side 0 0 150 844 *Home|Search|Profile
```

## Bars and overlays (docked when written without coordinates)

Docked components take the whole width and stack in file order. Give four numbers instead to place them yourself.

| Command | Docked position | Label | Notes |
|---|---|---|---|
| `status [time]` | top, 44 px | time, default `9:41` | battery and signal icons |
| `nav Title \| Back \| Action` | top, 52 px, below earlier docked `status`/`nav` | title centred, optional left and right link | `nav Title \|  \| Edit` leaves left empty |
| `tabs *A\|B\|C` | bottom, 72 px | one icon square plus label per part, `*` active | |
| `kbd` | bottom, 260 px, above earlier docked `tabs` | none | |
| `modal Title \| Body \| Btn1 \| *Btn2` | centred, up to 340 x 190 | title, body, then any number of buttons across the bottom; `*` = bold button | `.rN`. Body empty = placeholder lines |
| `sheet Title` | bottom, from 55 percent of the height down | title | `.rN`. Adds a grab handle. Put its content **after** it in the file. |
| `toast text` | centred, 60 px above the lowest docked bar so far | text | dark pill, put it after `tabs` and `kbd` |

The first free top edge is y = 44 after `status`, y = 96 after `status` + `nav`. The last free bottom edge is y = 772 after `tabs` on a phone (844 - 72).

```wf
phone
status 10:30
nav Chat | Back | Info
t 16 120 Messages go here
kbd
toast Message sent
```

```wf
phone
tabs *Home|Search|Profile
sheet Filters
chip 16 520 96 548 Open .f
btn 16 740 374 788 Apply
modal Discard changes? | You will lose your edits. | Keep editing | *Discard
```

## Layering

Items paint in file order. Later lines cover earlier ones.

| Command | Effect | Default |
|---|---|---|
| `dim [N]` | black layer over everything painted so far, N percent opaque | 45 to 60, depends on style |
| `blur [N]` | blurs everything painted so far, N is the blur radius | 4 |
| `z N` | every item after this line gets layer N (items sort by layer, then file order) | 0 |
| `.zN` flag | layer for that one item, e.g. `b 10 10 100 100 .z5` | the current `z` |

`dim` and `blur` are items too: they work on the items that sort before them. See `../SKILL.md` for the pattern.

```wf
phone
nav Photos | | Select
i 16 120 374 400 Photo
blur 3
dim 40
modal Delete photo? | This cannot be undone. | Cancel | *Delete
```

```wf
phone
toast Saved .z9
i 16 120 374 400 Photo
b 100 200 300 300 Floating note .o .z5
```

## Defaults and sizes at a glance

| Thing | Value |
|---|---|
| Canvas | 390 x 844 |
| Frame padding around the canvas | 20 px (38 px in `spec`) |
| Text size `t` / `h` / `n` | 15 / 24 / 12 px, scaled by the style (sketch 1.15, blueprint 0.92, bold 1.08) |
| Corner radius | style value (6 in clean); `.rN` overrides on `b i video btn in sel seg card modal sheet` |
| Stroke width | style value (1.5 in clean) |
| Seed | 7 (`--seed N` changes the wobble of sketch, drawn, notebook, whiteboard and the bar heights of `chart` and `table` cells) |
