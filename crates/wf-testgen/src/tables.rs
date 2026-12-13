//! The matrix tables of the golden test suite, all in one place.
//!
//! Every row becomes one or more `.wf` inputs under `tests/cases/` plus manifest
//! entries. Add a row here, run `cargo run -j 4 -p wf-testgen`, then approve the
//! expected output with `WF_APPROVE=1 cargo test -j 4 -p wf-cli --test golden`.
//!
//! Section names are `s<spec number>-<slug>`. For commands (spec section 9, whose
//! headings have no number) the number is `9.<n>`, `n` = position of the command's
//! heading inside section 9 (a = 1, av = 2, ..., btn = 6, ..., tog = 41, z = 44).

/// Layer b (b-styles): one input, rendered as svg in all 11 styles.
pub struct Single {
    pub section: &'static str,
    pub name: &'static str,
    pub src: &'static str,
}

/// Layer b: every command, one small input each (all styles, svg).
pub const B_COMMANDS: &[Single] = &[
    Single { section: "s9.6-btn", name: "btn", src: "phone\nbtn 20 20 200 56 Save\n" },
    Single { section: "s9.41-tog", name: "tog", src: "phone\ntog 20 20 80 56 Wifi .on\n" },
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
    section: "s9.6-btn",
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
}

pub const A_BYTES: &[Bytes] = &[
    Bytes { name: "bom", bytes: b"\xEF\xBB\xBFphone\nbtn 20 20 200 56 Save\n", exit: 0 },
    Bytes { name: "invalid-utf8", bytes: b"phone\nbtn 20 20 200 56 \xFF\xFE\n", exit: 1 },
];
