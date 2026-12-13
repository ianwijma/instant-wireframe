// Quick reference data. Built from the cheat sheet in docs/wf-language.md (section 1.2).
// Command row: [name, what, args, flags, docks, parts, example]

export const COMMANDS = [
  ["phone", "canvas size preset", "", "", "", false, "phone"],
  ["WxH", "canvas size", "", "", "", false, "400x300"],
  ["s", "canvas size", "w h", "", "", false, "s 400 300"],
  ["g", "grid units, not pixels", "gx gy", "", "", false, "g 39 84.4"],
  ["style", "pick a style", "name", "", "", false, "style sketch"],
  ["z", "layer for what follows", "[layer]", "", "", false, "z 1"],
  ["use", "include a .wf file (command line only)", "path", "", "", false, "use parts/header.wf"],
  ["dim", "darken what is above", "[percent]", "", "", false, "dim 40"],
  ["blur", "blur what is above", "[radius]", "", "", false, "blur 6"],
  ["b", "box", "x1 y1 x2 y2", ".f .o .d .rN", "", false, "b 10 10 200 80 Card .f"],
  ["i", "image placeholder", "x1 y1 x2 y2", ".f .o .d .rN", "", false, "i 10 10 200 120 Photo"],
  ["o", "ellipse", "x1 y1 x2 y2", ".f", "", false, "o 10 10 60 60 Ring .f"],
  ["av", "avatar", "x1 y1 x2 y2", "", "", false, "av 10 10 50 50 AB"],
  ["p", "text lines", "x1 y1 x2 y2", "", "", false, "p 10 10 200 80"],
  ["l", "line", "x1 y1 x2 y2", ".d", "", false, "l 10 10 200 10 .d"],
  ["a", "arrow", "x1 y1 x2 y2", ".d .n", "", false, "a 10 10 200 80 .n"],
  ["t", "text", "x y", ".b .c .r .m .N", "", false, "t 20 20 Hello .b"],
  ["h", "heading", "x y", ".b .c .r .m .N", "", false, "h 20 20 Title"],
  ["n", "note", "x y", ".b .c .r .N", "", false, "n 20 20 A note"],
  ["btn", "button", "x1 y1 x2 y2", ".s .rN", "", false, "btn 16 700 374 744 Send"],
  ["in", "text input", "x1 y1 x2 y2", ".rN", "", false, "in 10 10 300 54 Email"],
  ["search", "search field", "x1 y1 x2 y2", "", "", false, "search 10 10 300 50"],
  ["chk", "checkbox", "x1 y1 x2 y2", ".on", "", true, "chk 10 10 200 40 *Remember"],
  ["radio", "radio button", "x1 y1 x2 y2", ".on", "", true, "radio 10 10 200 40 Option .on"],
  ["tog", "switch", "x1 y1 x2 y2", ".on", "", true, "tog 10 10 300 40 Alerts .on"],
  ["slider", "slider", "x1 y1 x2 y2", ".pN", "", false, "slider 10 10 300 30 .p30"],
  ["prog", "progress bar", "x1 y1 x2 y2", ".pN", "", false, "prog 10 10 300 20 .p70"],
  ["list", "rows", "x1 y1 x2 y2", ".nN", "", true, "list 10 10 300 230 A | *B | C"],
  ["card", "card with image", "x1 y1 x2 y2", ".rN", "", false, "card 10 10 190 160 Trip"],
  ["video", "video player", "x1 y1 x2 y2", ".f .o .d .rN", "", false, "video 10 10 200 120"],
  ["seg", "segmented control", "x1 y1 x2 y2", ".rN", "", true, "seg 10 10 300 44 Day | *Week"],
  ["sel", "select box", "x1 y1 x2 y2", ".rN", "", false, "sel 10 10 200 50 Country"],
  ["chip", "chip", "x1 y1 x2 y2", ".f", "", false, "chip 10 10 80 38 Tag .f"],
  ["badge", "badge", "x1 y1 x2 y2", "", "", false, "badge 10 10 40 28 12"],
  ["table", "table", "x1 y1 x2 y2", ".nN", "", true, "table 10 10 300 200 A | B .n3"],
  ["chart", "bar chart", "x1 y1 x2 y2", ".nN", "", false, "chart 10 10 190 120 .n5"],
  ["ico", "icon (label = name: gear, home, user, plus, search, bell, menu, close, check, more, chevron, arrow, folder, file, trash, edit, star, heart, mail, calendar, lock, download, link, info)", "x1 y1 x2 y2", "", "", false, "ico 10 10 50 50 gear"],
  ["side", "sidebar", "x1 y1 x2 y2", "", "", true, "side 0 0 200 300 Home | *Reports"],
  ["nav", "top bar", "[x1 y1 x2 y2]", "", "top 52", true, "nav Title | Back | Edit"],
  ["tabs", "bottom tab bar", "[x1 y1 x2 y2]", "", "bottom 72", true, "tabs Home | *Search | Me"],
  ["status", "status bar", "[x1 y1 x2 y2]", "", "top 44", false, "status 10:30"],
  ["kbd", "keyboard", "[x1 y1 x2 y2]", "", "bottom 260", false, "kbd"],
  ["modal", "dialog", "[x1 y1 x2 y2]", ".rN", "centred", true, "modal Title | Body | Cancel | OK"],
  ["sheet", "bottom sheet", "[x1 y1 x2 y2]", ".rN", "bottom 45%", false, "sheet Share"],
  ["toast", "toast", "[x1 y1 x2 y2]", "", "above bottom", false, "toast Saved"],
  ["menu", "dropdown menu (- = divider)", "x1 y1 x2 y2", ".rN .nN", "", true, "menu 10 10 170 150 Profile | *Settings | - | Sign out"],
  ["tip", "tooltip (pointer bottom centre)", "x1 y1 x2 y2", "", "", false, "tip 40 10 160 50 Save your work"],
];

export const FLAGS = [
  [".b", "bold"],
  [".c", "centre"],
  [".r", "right"],
  [".m", "muted"],
  [".f", "strong fill"],
  [".o", "opaque surface"],
  [".d", "dashed"],
  [".s", "secondary button"],
  [".on", "switched on"],
  [".n", "accent arrow"],
  [".rN", "corner radius"],
  [".zN", "layer"],
];

export const COLOURS = [
  [".red", "#d92d20"],
  [".green", "#15803d"],
  [".blue", "#2563eb"],
  [".orange", "#c2410c"],
  [".gray", "#6b7280"],
];

export const AMOUNTS = [
  [".N", "text size", "t 20 20 Hi .24"],
  [".pN", "percent", "prog 10 10 300 20 .p70"],
  [".nN", "count", "chart 10 10 190 120 .n5"],
];

export const RULES = [
  ["; ends a statement", "# plus a space starts a comment"],
  ["All four numbers or none", "x1 y1 x2 y2, not x y w h"],
  ["Text never wraps", "one t per line"],
  ["Later paints on top", "page, then blur, dim, dialog"],
  ["Unknown .word", "stays in the label and warns"],
  ["* marks the active part", "list A | *B | C"],
  ["t n h: y is the top", "not the baseline"],
  ["Backslash escapes", "\\; \\# \\| \\*"],
];

export const KNOWN_COMMANDS = new Set([
  ...COMMANDS.map((c) => c[0]),
  "tablet", "desktop", "laptop", "watch", "square",
  "box", "img", "text", "line", "arrow", "note", "button", "avatar", "toggle", "check", "para", "input",
]);
