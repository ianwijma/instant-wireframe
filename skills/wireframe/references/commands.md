# Command quick table

This is a quick table. The full entry of every command (arguments, flags, layering, warnings) is in
[docs/wf-language.md](https://github.com/ianwijma/instant-wireframe/blob/main/docs/wf-language.md), section 9 "Commands A-Z". If this table and the spec ever differ, the spec wins.

All widgets in one picture (source `../examples/gallery.wf`):

![Every widget](../assets/gallery.png)

Every command that makes an item also takes the layer flag `.zN`. Every box command and `t n h` also take the colour flags `.red .green .blue .orange .gray`. `.N` is a text size only (`t n h b`), `.pN` a percent, `.nN` a count. A flag the command does not use warns `has no effect`.

## Box commands (`x1 y1 x2 y2`)

| Command | Draws | Own flags | Parts `\|` |
|---|---|---|---|
| `b` (`box`) | rectangle | `.f .o .d .rN .N` (label size) | no |
| `i` (`img`) | image placeholder, label in a strip | `.f .o .d .rN` | no |
| `video` | video placeholder with play triangle | `.f .o .d .rN` | no |
| `o` | ellipse | `.f` | no |
| `av` (`avatar`) | filled disc, label = initials | none | no |
| `ico` | icon placeholder; label = icon name draws that icon (gear home user plus search bell menu close check more chevron arrow folder file trash edit star heart mail calendar lock download link info), unknown name warns | none | no |
| `l` (`line`) | line, keeps direction | `.d` | no |
| `a` (`arrow`) | arrow ending at x2 y2 | `.d .n` (ink) | no |
| `p` (`para`) | grey text lines | none | no |
| `btn` (`button`) | button | `.s` secondary, `.rN` | no |
| `in` (`input`) | text field, label = placeholder | `.rN` | no |
| `search` | search pill | none | no |
| `sel` | dropdown | `.rN` | no |
| `chk` (`check`) | checkbox | `.on` | `*` at the start only |
| `radio` | radio button | `.on` | `*` at the start only |
| `tog` (`toggle`) | switch | `.on` | `*` at the start only |
| `slider` | slider | `.pN` handle position | no |
| `prog` | progress bar | `.pN` filled part | no |
| `seg` | segmented control | `.rN` | yes, `*` active |
| `chip` | pill tag | `.f` | no |
| `badge` | small count or status | none | no |
| `list` | rows | `.nN` rows when no label, `.x` no chevron | yes, `*` bold |
| `card` | card with image area | `.rN` | no |
| `table` | header plus body rows | `.nN` body rows | yes, header cells |
| `chart` | bar chart placeholder, random bars | `.nN` bars | no |
| `side` | sidebar menu | none | yes, `*` highlighted |

## Docked bars and overlays (numbers optional)

| Command | Default rectangle | Notes |
|---|---|---|
| `status [time]` | top, 44 high | stacks from the top |
| `nav Title \| Back \| Action` | top, 52 high | draws its own `<` on Back |
| `tabs A \| *B \| C` | bottom, 72 high | `*` active |
| `kbd` | bottom, 260 high | keyboard |
| `modal Title \| Body \| Btn \| *Btn` | centred 340 x 190 | buttons are parts 3 and up |
| `sheet Title` | lower 45 percent | content after it, same layer |
| `toast Text` | above the lowest bar | write it after `tabs` and `kbd` |
| `menu x1 y1 x2 y2 A \| *B \| - \| C` | none, needs all four numbers | dropdown panel, equal rows, `*` bold, `-` divider (no row height), empty label = `.nN` placeholder rows (default 4), flags `.rN .nN .zN`, colours; overlay |
| `tip x1 y1 x2 y2 Text` | none, needs all four numbers | tooltip bubble (box minus 7 px at the bottom) with a pointer at bottom centre, tip at `y2`: put the box above its target; one line, no `\|` split; flags `.zN`, colours; overlay |

Docking follows paint order (layer, then source order), not plain source order. Docked rectangles ignore the grid. With 1 to 3 numbers a bar still docks and warns; other box commands are skipped with a warning.

## Point commands (`x y`)

| Command | Draws | Flags |
|---|---|---|
| `t` (`text`) | text, default 15 | `.b .c .r .m .N` |
| `h` | heading, bold, default 24 | `.c .r .m .N` |
| `n` (`note`) | note in ink, default 12 | `.b .c .r .N` |

`y` is the top of the text line. `.c` centres on x, `.r` ends at x.

## Setting commands

| Command | Effect |
|---|---|
| `phone tablet desktop laptop watch square` | canvas 390x844, 820x1180, 1440x900, 1280x800, 198x242, 600x600 |
| `WxH`, `s W H` | canvas size (1 to 8192 per side) |
| `g GX GY` | grid: the canvas is GX by GY units for box and point coordinates |
| `style NAME` | file default style (`-s` wins). Lower case, raw rest of the line |
| `z N` | layer for the items after it |
| `use PATH` | include another `.wf` file here (other extensions are skipped with a warning, not read) (CLI with `-f` or the working directory; not in the playground). Path relative to the including file, `"quoted"` for spaces. Canvas statements and `z` of the part stay in the part. Cycles, depth over 16 and unreadable files warn and are skipped. Warnings name `file line N` |
| `dim [percent]` | dark layer over everything before it (`dim 0` is 0) |
| `blur [radius]` | blur everything before it (0 to 50) |

## Limits worth knowing

Canvas side 1 to 8192, source 1 MiB, 10,000 statements, coordinates plus or minus 1,000,000, text size 1 to 512, `.pN` 0 to 100, `.nN` 0 to 1000, 100 parts per label, 8 `blur` statements. Over a limit: clamped, with a warning `X: you entered A, using B`. The full table is spec section 11.4.
