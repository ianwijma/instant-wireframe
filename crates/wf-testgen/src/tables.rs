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

/// Layer b: every command, one small input each (all styles, svg).
pub const B_COMMANDS: &[Single] = &[
    Single { section: "s9-btn", name: "btn", src: "phone\nbtn 20 20 200 56 Save\n" },
    Single { section: "s9-tog", name: "tog", src: "phone\ntog 20 20 80 56 Wifi .on\n" },
];

/// Layer b: grouped sheets, rendered as png (scaled) in all 11 styles.
pub const B_SHEETS: &[Single] = &[Single {
    section: "s7.3-sheets",
    name: "controls",
    src: "phone\nbtn 20 20 200 56 Save\ntog 20 80 80 116 Wifi .on\nchk 20 130 44 154 Agree .on\n",
}];

/// Layer c (c-pairs): flag combinations of one command, pairwise covered.
/// Each factor is a list of alternatives; "" means the flag is absent.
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

pub const C_PAIRS: &[Pairs] = &[Pairs {
    section: "s9-btn",
    name: "btn",
    head: "btn 20 20 200 56",
    label: "Save",
    factors: &[&["", ".s"], &["", ".red", ".blue"], &["", ".r8", ".r0"], &["", ".z2"]],
    png: true,
}];

/// Layer c: every colour flag in every style (svg). `{c}` is the flag name.
pub struct Colors {
    pub section: &'static str,
    pub name: &'static str,
    pub src: &'static str,
    pub png: bool,
}

pub const C_COLORS: &[Colors] = &[Colors {
    section: "s6.9-colors",
    name: "btn",
    src: "phone\nbtn 20 20 200 56 Save .{c}\n",
    png: false,
}];

/// Layer d (d-canvas): canvas sizes, presets and grid units across styles.
pub struct Canvas {
    pub section: &'static str,
    pub name: &'static str,
    pub src: &'static str,
    pub png: bool,
}

pub const D_CANVAS: &[Canvas] = &[
    Canvas { section: "s4.1-size", name: "small", src: "120x80\nbox 10 10 110 70 Hi\n", png: true },
    Canvas { section: "s4.3-grid", name: "grid-10", src: "200x100\ng 10 10\nbtn 1 1 10 5 Go\n", png: false },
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
