//! The matrix tables of the golden test suite, all in one place.
//!
//! Every row becomes one or more `.wf` inputs under `tests/cases/` plus manifest
//! entries. Add a row here, run `cargo run -j 4 -p wf-testgen`, then approve the
//! expected output with `WF_APPROVE=1 cargo test -j 4 -p wf-cli --test golden`.
//!
//! Section names are `s<spec number>-<slug>`. For commands (spec section 9, whose
//! headings have no number) the section is `s9-<cmd>` (heading `### \`cmd\``).

/// Layer b (b-styles): one input, rendered as svg in all 11 styles.
pub struct Single {
    pub section: &'static str,
    pub name: &'static str,
    pub src: &'static str,
}

/// Layer b: every command of `wf_core::commands()` (42), one small input each:
/// its main forms, parts and flags. All 11 styles, svg. The `.wf` file is named
/// like the command. Canvases are small; docked commands get a phone-like width.
pub const B_COMMANDS: &[Single] = &[
    Single { section: "s9-a", name: "a", src: "s 240 120\na 20 20 220 20 .n\na 20 50 220 90 .d\na 220 110 20 70\n" },
    Single { section: "s9-av", name: "av", src: "s 200 80\nav 10 10 60 60 AB\nav 80 10 130 60 CD\nav 150 20 180 50 E\n" },
    Single {
        section: "s9-b",
        name: "b",
        src: "s 260 160\nb 10 10 120 70 Plain\nb 140 10 250 70 Filled .f\nb 10 90 120 150 Surface .o\nb 140 90 250 150 Dashed .d .r12\n",
    },
    Single { section: "s9-badge", name: "badge", src: "s 200 60\nbadge 10 10 40 28 12\nbadge 60 10 120 30 New\nbadge 140 10 190 34 99+\n" },
    Single { section: "s9-blur", name: "blur", src: "s 240 120\nb 10 10 230 110 Page content\nt 20 50 Blurred text\nblur 4\nbtn 60 40 180 80 Sharp\n" },
    Single { section: "s9-btn", name: "btn", src: "s 260 150\nbtn 10 10 250 50 Save\nbtn 10 60 250 100 Cancel .s\nbtn 10 110 130 140 Pill .r20\n" },
    Single { section: "s9-card", name: "card", src: "s 240 180\ncard 10 10 120 170 Trip\ncard 130 10 230 170 .r0\n" },
    Single { section: "s9-chart", name: "chart", src: "s 240 140\nchart 10 10 110 130\nchart 120 10 230 130 .n4\n" },
    Single { section: "s9-chip", name: "chip", src: "s 260 90\nchip 10 10 80 38 Tag\nchip 90 10 170 38 Filled .f\nchip 10 50 120 78 Longer tag\n" },
    Single { section: "s9-chk", name: "chk", src: "s 240 120\nchk 10 10 230 40 Off\nchk 10 45 230 75 On .on\nchk 10 80 230 110 *Star on\n" },
    Single { section: "s9-dim", name: "dim", src: "s 240 120\nb 10 10 230 110 Page\nt 20 50 Under the dim\ndim 35\nbtn 60 70 180 100 Above\n" },
    Single { section: "s9-g", name: "g", src: "s 200 100\ng 10 5\nb 1 1 5 4 Cell\nb 6 1 9 4 .f\nt 1 4.5 Grid\n" },
    Single { section: "s9-h", name: "h", src: "s 260 130\nh 10 10 Heading\nh 10 45 Small .16\nh 10 75 Muted .m\nh 250 100 Right .r\nh 130 100 Mid .c\n" },
    Single {
        section: "s9-i",
        name: "i",
        src: "s 260 160\ni 10 10 120 80 Photo\ni 140 10 250 80 Filled .f\ni 10 90 120 150 Dashed .d\ni 140 90 250 150 Surface .o .r12\n",
    },
    Single { section: "s9-ico", name: "ico", src: "s 200 80\nico 10 10 50 50\nico 70 10 130 70\nico 150 20 180 50\n" },
    Single { section: "s9-ico", name: "ico-named", src: "s 200 80\nico 10 10 50 50 gear\nico 70 10 130 70 heart .red\nico 150 20 190 40 arrow\n" },
    Single { section: "s9-in", name: "in", src: "s 260 150\nin 10 10 250 50 Email\nin 10 55 250 95 Rounded .r20\nin 10 100 250 140\n" },
    Single { section: "s9-kbd", name: "kbd", src: "s 320 360\nkbd 10 10 310 130\nkbd\n" },
    Single { section: "s9-l", name: "l", src: "s 220 100\nl 10 10 210 10\nl 10 30 210 90\nl 10 50 210 50 .d\n" },
    Single { section: "s9-list", name: "list", src: "s 260 260\nlist 10 10 250 130 Inbox | *Sent | Drafts\nlist 10 140 250 250 .n3\n" },
    Single {
        section: "s9-modal",
        name: "modal",
        src: "s 320 320\nb 0 0 320 320 Page\nmodal Delete item? | This cannot be undone. | Cancel | *Delete\n",
    },
    Single {
        section: "s9-n",
        name: "n",
        src: "s 260 110\nn 10 10 A note\nn 10 30 Bold .b\nn 250 50 Right .r\nn 130 70 Centred .c\nn 10 90 Bigger .18\n",
    },
    Single { section: "s9-nav", name: "nav", src: "s 320 200\nnav Settings | Back | Done\nnav 0 100 320 152 Title only\n" },
    Single {
        section: "s9-o",
        name: "o",
        src: "s 260 130\no 10 10 70 70 Ring\no 90 10 150 70 Filled .f\no 170 10 250 70\no 10 80 250 120 Wide .f\n",
    },
    Single { section: "s9-p", name: "p", src: "s 220 140\np 10 10 210 70\np 10 80 210 100\np 10 110 110 130\n" },
    Single { section: "s9-prog", name: "prog", src: "s 260 100\nprog 10 10 250 20\nprog 10 40 250 52 .p80\nprog 10 70 250 84 .p0\n" },
    Single { section: "s9-radio", name: "radio", src: "s 240 120\nradio 10 10 230 40 Off\nradio 10 45 230 75 On .on\nradio 10 80 230 110 *Star on\n" },
    Single { section: "s9-s", name: "s", src: "s 300 300\ns 200 100\nb 5 5 195 95 Canvas 200 x 100\n" },
    Single { section: "s9-search", name: "search", src: "s 280 120\nsearch 10 10 270 50\nsearch 10 60 270 100 Find a message\n" },
    Single {
        section: "s9-seg",
        name: "seg",
        src: "s 280 150\nseg 10 10 270 44 Day | *Week | Month\nseg 10 56 270 90 A | B .r4\nseg 10 100 270 134\n",
    },
    Single { section: "s9-sel", name: "sel", src: "s 260 110\nsel 10 10 250 50 Country\nsel 10 60 250 100 Rounded .r20\n" },
    Single { section: "s9-sheet", name: "sheet", src: "s 320 360\nb 0 0 320 360 Page\nsheet Share\n" },
    Single { section: "s9-side", name: "side", src: "s 240 240\nside 0 0 200 240 Home | *Reports | Admin | Billing\n" },
    Single { section: "s9-slider", name: "slider", src: "s 260 100\nslider 10 10 250 30\nslider 10 40 250 60 .p20\nslider 10 70 250 90 .p100\n" },
    Single { section: "s9-status", name: "status", src: "s 320 120\nstatus 10:30\nstatus 0 60 320 104\n" },
    Single { section: "s9-style", name: "style", src: "s 220 100\nstyle sketch\nb 10 10 210 90 Style statement\n" },
    Single {
        section: "s9-t",
        name: "t",
        src: "s 260 130\nt 10 10 Body text\nt 10 35 Bold .b\nt 10 60 Muted .m\nt 250 85 Right .r\nt 130 105 Centred .c .b\n",
    },
    Single {
        section: "s9-table",
        name: "table",
        src: "s 300 180\ntable 10 10 290 100 Name | Role | Team .n3\ntable 10 110 290 170 .n2\n",
    },
    Single { section: "s9-tabs", name: "tabs", src: "s 320 200\ntabs Home | *Search | Me\n" },
    Single {
        section: "s9-menu",
        name: "menu",
        src: "s 260 200\nmenu 10 10 140 110 Profile | *Settings | - | Sign out\nmenu 150 10 250 110 .n3\nmenu 10 120 140 190 Cut | Copy .r4\n",
    },
    Single { section: "s9-tip", name: "tip", src: "s 260 130\ntip 10 10 130 44 Save your work\nb 40 50 100 90 Save\ntip 150 10 250 44 Gray .gray\n" },
    Single { section: "s9-toast", name: "toast", src: "s 320 140\ntoast Saved\ntoast 20 10 300 50 Sent\n" },
    Single { section: "s9-tog", name: "tog", src: "s 260 120\ntog 10 10 250 40 Off\ntog 10 45 250 75 On .on\ntog 10 80 250 110 *Star on\n" },
    Single { section: "s9-video", name: "video", src: "s 260 150\nvideo 10 10 120 140\nvideo 140 10 250 70 .f\nvideo 140 80 250 140 .d .r10\n" },
    Single { section: "s9-z", name: "z", src: "s 200 100\nz 1\nb 20 20 120 80 Painted last .f\nz 0\nb 80 10 190 70 Painted first\n" },
];

/// Layer b: grouped sheets, one per theme, rendered as svg AND png in all 11
/// styles. They cover the per-style tables of spec 7.1 (colour roles) and 7.2
/// (stroke, font, radius, extras): between them every role (background, surface,
/// ink, strong, muted, accent, button text) and every extra shows up. Input name
/// is `sheet-<name>`; `scale` is the png scale (small files).
pub struct Sheet {
    pub section: &'static str,
    pub name: &'static str,
    pub scale: &'static str,
    pub src: &'static str,
}

pub const B_SHEETS: &[Sheet] = &[
    // all 24 named icons of `ico`
    Sheet {
        section: "s9-ico",
        name: "icons",
        scale: "1",
        src: "s 360 240\n\
ico 10 10 50 50 gear\n\
ico 70 10 110 50 home\n\
ico 130 10 170 50 user\n\
ico 190 10 230 50 plus\n\
ico 250 10 290 50 search\n\
ico 310 10 350 50 bell\n\
ico 10 70 50 110 menu\n\
ico 70 70 110 110 close\n\
ico 130 70 170 110 check\n\
ico 190 70 230 110 more\n\
ico 250 70 290 110 chevron\n\
ico 310 70 350 110 arrow\n\
ico 10 130 50 170 folder\n\
ico 70 130 110 170 file\n\
ico 130 130 170 170 trash\n\
ico 190 130 230 170 edit\n\
ico 250 130 290 170 star\n\
ico 310 130 350 170 heart\n\
ico 10 190 50 230 mail\n\
ico 70 190 110 230 calendar\n\
ico 130 190 170 230 lock\n\
ico 190 190 230 230 download\n\
ico 250 190 290 230 link\n\
ico 310 190 350 230 info\n",
    },
    // form controls: accent fills, strong track, muted placeholder, surface handle
    Sheet {
        section: "s7.1-colour-roles",
        name: "controls",
        scale: "0.7",
        src: "s 360 410\n\
btn 10 10 170 46 Save\n\
btn 190 10 350 46 Cancel .s\n\
in 10 56 350 92 Email\n\
search 10 100 350 136 Find\n\
chk 10 146 170 172 Agree .on\n\
radio 190 146 350 172 Pick .on\n\
chk 10 178 170 204 Off\n\
radio 190 178 350 204 Off\n\
tog 10 214 350 240 Wifi .on\n\
tog 10 246 350 272 Bluetooth\n\
slider 10 282 350 302 .p40\n\
prog 10 312 350 324 .p60\n\
seg 10 334 350 368 Day | *Week | Month\n\
sel 10 376 350 400 Country\n",
    },
    // navigation: status, nav, tabs, side, list rows
    Sheet {
        section: "s7.1-colour-roles",
        name: "navigation",
        scale: "0.7",
        src: "s 460 440\n\
side 0 0 140 440 Home | *Reports | Admin | Billing\n\
status 150 0 450 44\n\
nav 150 44 450 96 Inbox | Back | Edit\n\
list 160 100 440 360 Ana | *Ben | Cleo | Dee | Eli\n\
tabs 150 368 450 440 Mail | *Chat | Me\n",
    },
    // data: table, chart, card, list, chip, badge, paragraph
    Sheet {
        section: "s7.1-colour-roles",
        name: "data",
        scale: "0.7",
        src: "s 440 400\n\
table 10 10 430 130 Name | Role | Team .n3\n\
chart 10 140 210 270 .n6\n\
card 220 140 430 270 Trip\n\
chip 10 280 90 308 Tag\n\
chip 100 280 190 308 Filled .f\n\
badge 200 284 240 304 12\n\
list 250 280 430 390 .n3\n\
p 10 320 190 390\n",
    },
    // overlays: page, blur, dim, modal, toast (paint order)
    Sheet {
        section: "s7.1-colour-roles",
        name: "overlay-modal",
        scale: "0.7",
        src: "s 340 420\n\
h 20 20 Settings\n\
list 20 70 320 230 General | Privacy | Storage | About\n\
btn 20 250 320 290 Save changes\n\
t 20 310 Last saved today .m\n\
blur 3\n\
dim\n\
modal Delete item? | This cannot be undone. | Cancel | *Delete\n\
toast Saved\n",
    },
    Sheet {
        section: "s7.1-colour-roles",
        name: "overlay-sheet",
        scale: "0.7",
        src: "s 340 420\n\
nav 0 0 340 52 Photos | Back | Select\n\
i 16 70 160 200 One\n\
i 180 70 324 200 Two\n\
dim 30\n\
sheet Share\n\
btn 24 290 316 334 Copy link\n\
btn 24 344 316 388 Message .s\n",
    },
    // feedback: colour flags for state, progress, toast, badge
    Sheet {
        section: "s7.1-colour-roles",
        name: "feedback",
        scale: "0.7",
        src: "s 340 330\n\
t 20 14 Saved .green .b\n\
t 20 40 Needs attention .orange .b\n\
t 20 66 Failed .red .b\n\
t 20 92 Info .blue .b\n\
t 20 118 Disabled .gray .b\n\
prog 20 150 320 162 .p70 .green\n\
prog 20 174 320 186 .p30 .red\n\
chip 20 204 90 232 Done .f .green\n\
chip 100 204 170 232 Late .f .red\n\
badge 190 208 230 228 3 .orange\n\
toast 20 246 320 290 Changes saved .blue\n",
    },
    // media and text: heading, sizes, bold, muted, note, avatar, images, icons (fonts)
    Sheet {
        section: "s7.2-stroke-font-extras",
        name: "media-text",
        scale: "0.7",
        src: "s 400 380\n\
h 16 12 Heading 24\n\
t 16 52 Body text 15\n\
t 16 76 Bold text .b\n\
t 16 100 Muted text .m\n\
t 16 124 Small text .11\n\
t 16 144 Large text .22\n\
n 16 180 A note in the accent colour\n\
av 16 210 66 260 AB\n\
av 76 210 126 260 CD\n\
ico 140 210 180 250\n\
i 200 200 384 290 Photo\n\
video 16 280 196 370\n\
p 210 300 384 370\n",
    },
    // layout and shapes: b, o, l, a, grid, layers
    Sheet {
        section: "s7.2-stroke-font-extras",
        name: "layout",
        scale: "0.7",
        src: "s 400 340\n\
g 20 17\n\
b 1 1 9 6 Box\n\
b 11 1 19 6 Fill .f\n\
o 1 7 6 14 Oval\n\
o 7 7 12 14 Filled .f\n\
l 13 8 19 8\n\
l 13 10 19 10 .d\n\
a 13 12 19 14\n\
a 19 16 1 15 .n\n\
z 1\n\
b 3 2 8 5 Top .o\n",
    },
    // decoration: fills, dashes, radius (stroke, radius, hatch per style)
    Sheet {
        section: "s7.2-stroke-font-extras",
        name: "decoration",
        scale: "0.7",
        src: "s 380 400\n\
b 10 10 120 70 Plain\n\
b 130 10 240 70 Fill .f\n\
b 250 10 370 70 Surface .o\n\
b 10 80 120 140 Dashed .d\n\
b 130 80 240 140 Round .r24\n\
b 250 80 370 140 Square .r0\n\
i 10 150 120 220 Photo\n\
video 130 150 240 220 .f\n\
card 250 150 370 220\n\
btn 10 230 120 270 Solid\n\
btn 130 230 240 270 Outline .s\n\
btn 250 230 370 270 Pill .r40\n\
chip 10 280 100 308 Chip\n\
chip 110 280 200 308 Chip .f\n\
badge 210 284 250 304 5\n\
in 10 320 370 356 Placeholder .r18\n\
sel 10 360 370 392 Choice\n",
    },
];

/// Layer c (c-pairs): flag combinations of one command, pairwise covered.
/// Each factor is a list of alternatives; "" means the flag is absent. A factor
/// holds the flags that exclude each other (two colours: the leftmost wins; `.f`
/// and `.o`: one fill; `.c` and `.r`: one anchor), so such a pair is never combined.
/// Every other pair of flags of `wf_core::flags_for` meets in at least one row.
/// The colour factor has no "" level (the absent colour is covered by layer a and
/// by the flag factors that also take "").
/// The input is `<head> <label> <chosen flags...>`; one file per combination.
pub struct Pairs {
    pub section: &'static str,
    pub name: &'static str,
    pub head: &'static str,
    pub label: &'static str,
    pub factors: &'static [&'static [&'static str]],
    /// Also render the first combination as png.
    pub png: bool,
}

const COL: &[&str] = &[".red", ".green", ".blue", ".orange", ".gray"];
const Z: &[&str] = &["", ".z2"];
const DASH: &[&str] = &["", ".d"];
const ON: &[&str] = &["", ".on"];
const FILL: &[&str] = &["", ".f"];
const RAD: &[&str] = &["", ".r16"];
const FILL_OR_SURFACE: &[&str] = &["", ".f", ".o"];
const ANCHOR: &[&str] = &["", ".c", ".r"];
const COUNT: &[&str] = &["", ".n3"];
const PCT: &[&str] = &["", ".p70"];
const SIZE: &[&str] = &["", ".20"];

const fn pairs(
    section: &'static str,
    name: &'static str,
    head: &'static str,
    label: &'static str,
    factors: &'static [&'static [&'static str]],
    png: bool,
) -> Pairs {
    Pairs { section, name, head, label, factors, png }
}

pub const C_PAIRS: &[Pairs] = &[
    pairs("s9-a", "a", "a 20 20 200 80", "", &[COL, DASH, &["", ".n"], Z], false),
    pairs("s9-b", "b", "b 20 20 200 80", "Box", &[COL, FILL_OR_SURFACE, DASH, RAD, SIZE, Z], true),
    pairs("s9-btn", "btn", "btn 20 20 200 64", "Save", &[COL, &["", ".s"], &["", ".r20"], Z], true),
    pairs("s9-card", "card", "card 20 20 200 160", "Trip", &[COL, RAD, Z], true),
    pairs("s9-chart", "chart", "chart 20 20 200 120", "", &[COL, &["", ".n5"], Z], true),
    pairs("s9-chip", "chip", "chip 20 20 100 48", "Tag", &[COL, FILL, Z], true),
    pairs("s9-chk", "chk", "chk 20 20 200 50", "Agree", &[COL, ON, Z], true),
    pairs("s9-h", "h", "h 200 20", "Head", &[COL, ANCHOR, &["", ".m"], &["", ".30"], Z], true),
    pairs("s9-i", "i", "i 20 20 200 120", "Photo", &[COL, FILL_OR_SURFACE, DASH, RAD, Z], true),
    pairs("s9-ico", "ico-named", "ico 20 20 60 60", "star", &[COL, Z], false),
    pairs("s9-in", "in", "in 20 20 300 64", "Email", &[COL, RAD, Z], true),
    pairs("s9-l", "l", "l 20 20 200 20", "", &[COL, DASH, Z], false),
    pairs("s9-list", "list", "list 20 20 300 160", "", &[COL, COUNT, &["", ".x"], Z], true),
    pairs("s9-modal", "modal", "modal", "Delete? | Sure? | Cancel | *OK", &[COL, RAD, Z], false),
    pairs("s9-n", "n", "n 200 20", "Note", &[COL, &["", ".b"], ANCHOR, &["", ".24"], Z], false),
    pairs("s9-o", "o", "o 20 20 120 120", "Ring", &[COL, FILL, Z], true),
    pairs("s9-prog", "prog", "prog 20 20 300 32", "", &[COL, PCT, Z], false),
    pairs("s9-radio", "radio", "radio 20 20 200 50", "Pick", &[COL, ON, Z], false),
    pairs("s9-menu", "menu", "menu 20 20 200 160", "Cut | *Copy | - | Paste", &[COL, COUNT, Z], true),
    pairs("s9-tip", "tip", "tip 20 20 160 60", "Tap to open", &[COL, Z], true),
    pairs("s9-seg", "seg", "seg 20 20 300 56", "Day | *Week | Month", &[COL, RAD, Z], true),
    pairs("s9-sel", "sel", "sel 20 20 300 64", "Country", &[COL, RAD, Z], true),
    pairs("s9-sheet", "sheet", "sheet", "Share", &[COL, RAD, Z], false),
    pairs("s9-slider", "slider", "slider 20 20 300 40", "", &[COL, PCT, Z], true),
    pairs("s9-t", "t", "t 200 20", "Hello", &[COL, &["", ".b"], ANCHOR, &["", ".m"], &["", ".24"], Z], true),
    pairs("s9-table", "table", "table 20 20 300 160", "Name | Role | Team", &[COL, COUNT, Z], true),
    pairs("s9-tog", "tog", "tog 20 20 300 50", "Alerts", &[COL, ON, Z], true),
    pairs("s9-video", "video", "video 20 20 200 120", "", &[COL, FILL_OR_SURFACE, DASH, RAD, Z], false),
];

/// Layer c: commands whose only flags are the colours and `.zN` (no other pair
/// exists). One input per command, clean svg, five statements, one per colour, each
/// with `.z2`: that is the pair colour x layer. `{c}` = colour, `{y}`/`{y2}` = top and
/// bottom of the i-th statement (`step` px apart, 10 px gap).
pub struct ColorOnly {
    pub section: &'static str,
    pub name: &'static str,
    pub tpl: &'static str,
    pub step: usize,
}

pub const C_COLOR_ONLY: &[ColorOnly] = &[
    ColorOnly { section: "s9-av", name: "av", tpl: "av 20 {y} 70 {y2} AB .{c} .z2", step: 60 },
    ColorOnly { section: "s9-badge", name: "badge", tpl: "badge 20 {y} 60 {y2} 7 .{c} .z2", step: 40 },
    ColorOnly { section: "s9-ico", name: "ico", tpl: "ico 20 {y} 60 {y2} .{c} .z2", step: 50 },
    ColorOnly { section: "s9-kbd", name: "kbd", tpl: "kbd 0 {y} 390 {y2} .{c} .z2", step: 90 },
    ColorOnly { section: "s9-nav", name: "nav", tpl: "nav 0 {y} 390 {y2} Title | Back | Done .{c} .z2", step: 70 },
    ColorOnly { section: "s9-p", name: "p", tpl: "p 20 {y} 300 {y2} .{c} .z2", step: 50 },
    ColorOnly { section: "s9-search", name: "search", tpl: "search 20 {y} 300 {y2} Find .{c} .z2", step: 50 },
    ColorOnly { section: "s9-side", name: "side", tpl: "side 0 {y} 200 {y2} Home | *Reports | Admin .{c} .z2", step: 160 },
    ColorOnly { section: "s9-status", name: "status", tpl: "status 0 {y} 390 {y2} 10:30 .{c} .z2", step: 54 },
    ColorOnly { section: "s9-tabs", name: "tabs", tpl: "tabs 0 {y} 390 {y2} Home | *Search | Me .{c} .z2", step: 90 },
    ColorOnly { section: "s9-toast", name: "toast", tpl: "toast 40 {y} 350 {y2} Saved .{c} .z2", step: 60 },
];

/// Layer c: every colour flag in every style. `{c}` is the flag name. One input
/// per colour holds a whole group of commands. Groups: all box commands that draw
/// and the point commands (`dim` and `blur` warn on colour flags and are in layer f).
/// `png_colors`: for those colours the png is stored too.
pub struct Colors {
    pub section: &'static str,
    pub name: &'static str,
    pub src: &'static str,
    pub png_colors: &'static [&'static str],
    pub scale: &'static str,
}

pub const C_COLORS: &[Colors] = &[
    Colors {
        section: "s6.9-colors",
        name: "controls",
        png_colors: &["red"],
        scale: "0.7",
        src: "s 360 420\n\
btn 10 10 170 46 Save .{c}\n\
btn 190 10 350 46 Cancel .s .{c}\n\
in 10 56 350 92 Email .{c}\n\
search 10 100 350 136 Find .{c}\n\
chk 10 146 170 172 Agree .on .{c}\n\
radio 190 146 350 172 Pick .on .{c}\n\
tog 10 182 350 208 Wifi .on .{c}\n\
slider 10 218 350 238 .p40 .{c}\n\
prog 10 248 350 260 .p60 .{c}\n\
seg 10 270 350 304 Day | *Week | Month .{c}\n\
sel 10 314 350 350 Country .{c}\n\
chip 10 360 110 388 Tag .f .{c}\n\
badge 130 362 170 384 7 .{c}\n\
av 190 356 230 396 AB .{c}\n",
    },
    Colors {
        section: "s6.9-colors",
        name: "shapes",
        png_colors: &["green"],
        scale: "0.7",
        src: "s 360 420\n\
t 10 8 Text .{c}\n\
h 140 4 Head .{c}\n\
n 270 10 Note .{c}\n\
b 10 40 110 90 Box .{c}\n\
b 120 40 220 90 Fill .f .{c}\n\
o 230 40 290 90 Oval .f .{c}\n\
l 10 100 110 100 .{c}\n\
a 120 100 220 130 .{c}\n\
i 10 140 110 200 Photo .{c}\n\
video 120 140 220 200 .{c}\n\
ico 230 140 270 180 .{c}\n\
card 10 210 110 320 Trip .{c}\n\
chart 120 210 250 320 .n5 .{c}\n\
p 260 210 350 320 .{c}\n\
list 10 330 170 410 A | *B | C .{c}\n\
table 180 330 350 410 A | B .n2 .{c}\n",
    },
    Colors {
        section: "s6.9-colors",
        name: "bars",
        png_colors: &["blue"],
        scale: "0.7",
        src: "s 560 520\n\
status 0 0 360 44 .{c}\n\
nav 0 44 360 96 Title | Back | Done .{c}\n\
modal 24 110 336 290 Delete? | Sure? | Cancel | *OK .{c}\n\
kbd 20 300 340 380 .{c}\n\
toast 40 390 320 430 Saved .{c}\n\
tabs 0 448 360 520 Home | *Search | Me .{c}\n\
side 380 0 560 260 Home | *Reports | Admin .{c}\n\
sheet 380 280 560 440 Share .{c}\n",
    },
];

/// Layer d (d-canvas): canvas sizes, presets and grid units. `all`: all 11 styles
/// (else clean). `scale`: when set the png is stored too (small scale).
pub struct Canvas {
    pub section: &'static str,
    pub name: &'static str,
    pub src: &'static str,
    pub all: bool,
    pub scale: Option<&'static str>,
}

const fn cv(section: &'static str, name: &'static str, src: &'static str, all: bool, scale: Option<&'static str>) -> Canvas {
    Canvas { section, name, src, all, scale }
}

pub const D_CANVAS: &[Canvas] = &[
    // presets: each one, with content that shows clipping at the canvas edge
    cv("s4.1-size", "preset-phone", "phone\nstatus\nnav Inbox | Back | Edit\nlist 16 110 374 330 Ana | *Ben | Cleo\nbtn 16 700 374 744 Send\ntabs Mail | *Chat | Me\n", true, None),
    cv("s4.1-size", "preset-tablet", "tablet\nnav Photos | Back | Select\ni 20 80 400 380 One\ni 420 80 800 380 Two\nb 700 1100 900 1300 Clipped corner\n", false, None),
    cv("s4.1-size", "preset-desktop", "desktop\nside 0 0 220 900 Home | *Reports | Admin\nh 260 30 Dashboard\ntable 260 90 1400 400 Name | Role | Team .n6\nchart 260 440 800 860 .n8\nb 1300 800 1600 1000 Clipped corner\n", false, None),
    cv("s4.1-size", "preset-laptop", "laptop\nnav Docs | Back | Edit\np 40 80 600 240\nvideo 640 80 1240 400\nbtn 40 700 240 750 Publish\n", false, None),
    cv(
        "s4.1-size",
        "preset-watch",
        "watch\nh 16 20 Steps\nt 16 56 8,412 .m\nprog 16 100 182 112 .p60\nbtn 16 190 182 226 Start\nb 150 200 300 300 Clipped\n",
        true,
        Some("0.75"),
    ),
    cv(
        "s4.1-size",
        "preset-square",
        "square\nb 20 20 580 580 Frame\no 150 150 450 450 Circle .f\nl 20 20 580 580 .d\nt 40 40 Corner text\nb 500 500 700 700 Clipped\n",
        true,
        Some("0.7"),
    ),
    // explicit sizes
    cv("s4.1-size", "tiny-1x1", "1x1\nb 0 0 1 1 X\n", false, None),
    cv("s4.1-size", "tiny-10x10", "10x10\nb 1 1 9 9\nt 0 0 Hi\n", true, None),
    cv("s4.1-size", "tiny-40x20", "40x20\nbtn 2 2 38 18 Go\n", false, None),
    cv("s4.1-size", "landscape-300x100", "300x100\nh 12 8 Wide\nbtn 12 50 142 86 Ok\nbtn 158 50 288 86 Cancel .s\n", true, None),
    cv("s4.1-size", "portrait-100x300", "100x300\nh 10 8 Tall\nbtn 10 50 90 86 Ok\nbtn 10 96 90 132 Cancel .s\nlist 10 150 90 290 A | B | C\n", true, None),
    cv("s4.1-size", "wxh-upper-case", "300X80\nt 10 10 Upper case X\n", false, None),
    cv("s4.1-size", "s-form", "s 200 120\nb 10 10 190 110 s 200 120\n", false, None),
    cv("s4.1-size", "last-size-wins", "desktop\n400x300\ns 200 120\nb 10 10 190 110 Last wins\n", false, None),
    cv("s4.1-size", "s-decimals", "s 200.6 100.4\nb 5 5 195 95 Rounded\n", false, None),
    // grid units
    cv("s4.3-grid", "grid-10x5", "200x100\ng 10 5\nb 1 1 9 4 Cell\nbtn 1 4 5 5 Go\nt 6 1 Grid text .12\nl 0 0 10 5 .d\n", false, Some("0.75")),
    cv("s4.3-grid", "grid-phone", "phone\ng 39 84.4\nb 2 8 37 20 Card on a 39 x 84.4 grid\nbtn 2 70 37 76 Go\nt 3 22 Grid text stays 15 px\n", false, None),
    cv("s4.3-grid", "grid-last-wins", "200x100\ng 2 2\nb 1 1 1.5 1.5 First\ng 10 5\nb 1 1 5 3 Last g wins\n", false, None),
    cv("s4.3-grid", "grid-negative", "200x100\ng -10 5\nb -1 1 -9 4 Mirrored\n", false, None),
    cv("s4.3-grid", "grid-zero-axis", "200x100\ng 0 5\nb 10 1 190 4 y scaled only\n", false, None),
    cv("s4.3-grid", "grid-fractional", "240x180\ng 4 3\nb 0.5 0.5 3.5 2.5 Fractional cells\no 1 1 2 2 .f\n", false, None),
    cv("s4.3-grid", "grid-not-scaled", "200x100\ng 10 5\nt 1 1 Size .20\nb 5 1 9 4 .r4\nstatus\n", false, None),
];

/// Byte-level inputs for the lexer (a-rules, `s6.1-bytes`): BOM, CR, control
/// characters, invalid UTF-8. Written as raw bytes, so no editor can change them.
pub struct Bytes {
    pub name: &'static str,
    pub bytes: &'static [u8],
    /// Expected exit code; when not 0 the case also compares stderr/stdout text.
    pub exit: i32,
    /// Compare stderr/stdout text (set when the input is meant to warn).
    pub text: bool,
}

const fn ok(name: &'static str, bytes: &'static [u8]) -> Bytes {
    Bytes { name, bytes, exit: 0, text: false }
}

const fn warns(name: &'static str, bytes: &'static [u8]) -> Bytes {
    Bytes { name, bytes, exit: 0, text: true }
}

pub const A_BYTES: &[Bytes] = &[
    ok("bom", b"\xEF\xBB\xBFphone\nbtn 20 20 200 56 Save\n"),
    Bytes { name: "invalid-utf8", bytes: b"phone\nbtn 20 20 200 56 \xFF\xFE\n", exit: 1, text: true },
    // BOM: removed once; a second one is part of the command word
    warns("bom-twice", b"\xEF\xBB\xBF\xEF\xBB\xBFs 200 60\nt 5 5 Hi\n"),
    ok("bom-only", b"\xEF\xBB\xBF"),
    // line ends
    ok("crlf", b"s 200 60\r\nt 5 5 one\r\nt 5 30 two\r\n"),
    ok("lone-cr", b"s 200 60\rt 5 5 one\rt 5 30 two\r"),
    ok("no-trailing-newline", b"s 200 60\nt 5 5 end"),
    warns("line-numbers-mixed-line-ends", b"s 200 60\r\nfrobnicate\rbtn Go\nt 5 5 x\r\n\r\nfrob2\n"),
    ok("comment-ends-at-cr", b"s 200 60\n# comment\rt 5 5 Hi\r"),
    warns("quote-ends-at-cr", b"s 200 60\nt 5 5 \"open\rt 5 30 next\r"),
    ok("u2028-is-whitespace", b"s 200 60\nt 5 5 a\xE2\x80\xA8b\n"),
    ok("unicode-whitespace-separators", b"s 200 60\nt\xE3\x80\x805\xC2\xA05\xE2\x80\x83Hi\xC2\xA0there\n"),
    ok("tab-is-whitespace", b"s 200 60\nt\t5\t5\ta\tb\n"),
    // control characters: removed, one warning per statement
    warns("control-char", b"s 200 60\nt 5 5 a\x01b\n"),
    warns("control-chars-two", b"s 200 60\nt 5 5 a\x01b\x02c\n"),
    warns("control-char-nul", b"s 200 60\nt 5 5 a\x00b\n"),
    warns("control-char-del", b"s 200 60\nt 5 5 a\x7Fb\n"),
    warns("control-char-u0085", b"s 200 60\nt 5 5 a\xC2\x85b\n"),
    warns("control-char-in-command", b"s 200 60\nt\x01 5 5 Hi\n"),
    warns("control-char-per-statement", b"s 200 60\nt 5 5 a\x01; t 5 30 b\x02\x03; t 5 45 c\n"),
    // empty inputs
    ok("empty-file", b""),
    ok("whitespace-only", b"  \n\t\n ;\n"),
];
