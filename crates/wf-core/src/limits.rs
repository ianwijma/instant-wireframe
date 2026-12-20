//! Hard limits on sizes and counts (decision 16). A value over a limit is
//! clamped and gives a warning `{what}: you entered {X}, using {Y}`.
//! Non-finite values are clamped the same way and never reach the output.

use crate::parser::Warning;

pub const MAX_SOURCE: usize = 1_048_576;
pub const MAX_STATEMENTS: usize = 10_000;
pub const MAX_SIDE: f64 = 8192.0;
pub const MAX_AREA: f64 = 16_777_216.0;
pub const MAX_COORD: f64 = 1_000_000.0;
pub const GRID_MIN: f64 = 0.01;
pub const GRID_MAX: f64 = 10_000.0;
pub const MAX_LAYER: f64 = 1_000_000.0;
pub const MAX_RADIUS: f64 = 1_000_000.0;
pub const TEXT_MIN: f64 = 1.0;
pub const TEXT_MAX: f64 = 512.0;
pub const PCT_MAX: f64 = 100.0;
pub const COUNT_MAX: f64 = 1000.0;
pub const MAX_PARTS: usize = 100;
pub const BLUR_MAX: f64 = 50.0;
pub const MAX_BLURS: usize = 8;
/// Files nested through `use` (the top file is not counted).
pub const MAX_USE_DEPTH: usize = 16;
/// Files included through `use` in one run (every inclusion counts, also of the same file).
pub const MAX_USE_FILES: usize = 256;
/// Per-shape loop iterations (internal, steps are widened, no warning).
pub const MAX_LOOP: usize = 2000;
pub const MAX_SVG: usize = 16 * 1024 * 1024;
pub const SCALE_MIN: f64 = 0.05;
pub const SCALE_MAX: f64 = 16.0;
pub const MAX_PIXELS: f64 = 64_000_000.0;

/// Where a warning belongs: a source line and statement (line 0 = none), and the
/// included file it is in (`None` = the top file).
#[derive(Clone, Copy, Debug)]
pub struct At<'a> {
    pub line: usize,
    pub stmt: &'a str,
    pub file: Option<&'a str>,
    /// Place of the statement in the expanded document (1-based, 0 = unknown); tells
    /// two inclusions of one file apart.
    pub seq: usize,
}

impl At<'_> {
    pub const NONE: At<'static> = At { line: 0, stmt: "", file: None, seq: 0 };
}

pub fn warn(warns: &mut Vec<Warning>, at: &At, msg: impl Into<String>) {
    let mut w = Warning::new(at.line, at.stmt, msg).in_file(at.file.map(String::from));
    w.seq = at.seq;
    warns.push(w);
}

/// Like [`warn`], with what to underline (`""` = the whole statement), the text under the
/// carets and a help.
pub fn warn_d(warns: &mut Vec<Warning>, at: &At, msg: impl Into<String>, span: &str, label: &str, help: Option<String>) {
    let mut w = Warning::new(at.line, at.stmt, msg).in_file(at.file.map(String::from)).label(label);
    w.seq = at.seq;
    if !span.is_empty() {
        w.span = Some(span.to_string());
    }
    w.help = help;
    warns.push(w);
}

/// The text a user entered, cut to 24 characters (`...` marks the cut).
pub fn shorten(s: &str) -> String {
    if s.chars().count() <= 24 {
        s.to_string()
    } else {
        let head: String = s.chars().take(21).collect();
        format!("{}...", head)
    }
}

/// A number as shown in a warning.
pub fn fmt_num(v: f64) -> String {
    if v == 0.0 {
        "0".to_string()
    } else if v.is_infinite() {
        if v > 0.0 { "inf".to_string() } else { "-inf".to_string() }
    } else {
        format!("{}", v)
    }
}

fn changed(what: &str, entered: &str, used: f64, help: Option<String>, at: &At, warns: &mut Vec<Warning>) {
    warn_d(warns, at, format!("{}: you entered {}, using {}", what, shorten(entered), fmt_num(used)), entered, &format!("clamped to {}", fmt_num(used)), help);
}

fn range_help(lo: f64, hi: f64) -> Option<String> {
    Some(format!("the allowed range is {}..{}", fmt_num(lo), fmt_num(hi)))
}

/// Clamps `v` into `lo..=hi`. NaN counts as 0 (then clamped). Warns when the value changed.
pub fn clamp(v: f64, lo: f64, hi: f64, what: &str, entered: &str, at: &At, warns: &mut Vec<Warning>) -> f64 {
    let base = if v.is_nan() { 0.0 } else { v };
    let out = base.clamp(lo, hi);
    if v.is_nan() || out != v {
        changed(what, entered, out, range_help(lo, hi), at, warns);
    }
    out
}

/// Grid divisor: 0 = off, otherwise the magnitude is clamped and the sign kept.
pub fn clamp_grid(v: f64, what: &str, entered: &str, at: &At, warns: &mut Vec<Warning>) -> f64 {
    if v == 0.0 {
        return 0.0;
    }
    let help = Some(format!("the allowed size is {}..{} (0 turns the grid off)", fmt_num(GRID_MIN), fmt_num(GRID_MAX)));
    if v.is_nan() {
        changed(what, entered, 0.0, help, at, warns);
        return 0.0;
    }
    let sign = if v < 0.0 { -1.0 } else { 1.0 };
    let mag = v.abs().clamp(GRID_MIN, GRID_MAX);
    let out = sign * mag;
    if out != v {
        changed(what, entered, out, help, at, warns);
    }
    out
}

/// Canvas size: each side `1..=8192`, area at most 16,777,216 (H is reduced).
pub fn canvas(w: f64, h: f64, ew: &str, eh: &str, at: &At, warns: &mut Vec<Warning>) -> (f64, f64) {
    let (w_in, h_in) = (w, h);
    let w = clamp(w, 1.0, MAX_SIDE, "canvas width", ew, at, warns);
    let mut h = clamp(h, 1.0, MAX_SIDE, "canvas height", eh, at, warns);
    if w * h > MAX_AREA {
        let h2 = (MAX_AREA / w).floor();
        warn_d(
            warns,
            at,
            format!("canvas area: you entered {}x{}, using {}x{}", shorten(&fmt_num(w_in)), shorten(&fmt_num(h_in)), fmt_num(w), fmt_num(h2)),
            "",
            "canvas is too large",
            Some(format!("the area (W x H) is at most {}", fmt_num(MAX_AREA))),
        );
        h = h2;
    }
    (w, h)
}

/// CLI `-x`: non-finite gives the default 1, otherwise `0.05..=16`.
pub fn clamp_scale(v: f64, entered: &str, at: &At, warns: &mut Vec<Warning>) -> f64 {
    if !v.is_finite() {
        changed("-x scale", entered, 1.0, Some("use a number like 1 or 2".to_string()), at, warns);
        return 1.0;
    }
    clamp(v, SCALE_MIN, SCALE_MAX, "-x scale", entered, at, warns)
}

/// Reduces `scale` so that `w*scale` by `h*scale` stays within the pixel cap.
pub fn fit_pixels(w: f64, h: f64, scale: f64, at: &At, warns: &mut Vec<Warning>) -> f64 {
    let px = (w * scale) * (h * scale);
    if px <= MAX_PIXELS || !px.is_finite() || w <= 0.0 || h <= 0.0 {
        return scale;
    }
    let s = (MAX_PIXELS / (w * h)).sqrt() * 0.9999;
    warn_d(
        warns,
        at,
        format!("output pixels: {}x{} px is over {}, using scale {}", fmt_num((w * scale).round()), fmt_num((h * scale).round()), fmt_num(MAX_PIXELS), fmt_num((s * 10000.0).floor() / 10000.0)),
        "",
        "image is too large",
        Some("use a smaller -x scale or a smaller canvas".to_string()),
    );
    (s * 10000.0).floor() / 10000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w() -> Vec<Warning> {
        vec![]
    }

    #[test]
    fn clamp_in_range_is_silent() {
        let mut ws = w();
        assert_eq!(clamp(5.0, 1.0, 9.0, "x", "5", &At::NONE, &mut ws), 5.0);
        assert!(ws.is_empty());
    }

    #[test]
    fn clamp_over_and_under_warn() {
        let mut ws = w();
        assert_eq!(clamp(9000.0, 1.0, 8192.0, "canvas width", "9000", &At::NONE, &mut ws), 8192.0);
        assert_eq!(ws[0].to_string(), "canvas width: you entered 9000, using 8192");
        assert_eq!(clamp(0.0, 1.0, 8192.0, "canvas width", "0", &At::NONE, &mut ws), 1.0);
        assert_eq!(ws.len(), 2);
    }

    #[test]
    fn clamp_non_finite() {
        let mut ws = w();
        assert_eq!(clamp(f64::INFINITY, 0.0, 100.0, "p", "1e999", &At::NONE, &mut ws), 100.0);
        assert_eq!(clamp(f64::NEG_INFINITY, -5.0, 5.0, "p", "-inf", &At::NONE, &mut ws), -5.0);
        assert_eq!(clamp(f64::NAN, 1.0, 5.0, "p", "nan", &At::NONE, &mut ws), 1.0);
        assert_eq!(ws.len(), 3);
    }

    #[test]
    fn entered_is_shortened() {
        let long = "9".repeat(40);
        assert_eq!(shorten(&long).chars().count(), 24);
        assert!(shorten(&long).ends_with("..."));
        assert_eq!(shorten("123"), "123");
    }

    #[test]
    fn grid_zero_is_off_and_sign_kept() {
        let mut ws = w();
        assert_eq!(clamp_grid(0.0, "g", "0", &At::NONE, &mut ws), 0.0);
        assert_eq!(clamp_grid(-0.001, "g", "-0.001", &At::NONE, &mut ws), -0.01);
        assert_eq!(clamp_grid(10001.0, "g", "10001", &At::NONE, &mut ws), 10000.0);
        assert_eq!(clamp_grid(24.0, "g", "24", &At::NONE, &mut ws), 24.0);
        assert_eq!(ws.len(), 2);
    }

    #[test]
    fn canvas_sides_and_area() {
        let mut ws = w();
        assert_eq!(canvas(390.0, 844.0, "390", "844", &At::NONE, &mut ws), (390.0, 844.0));
        assert!(ws.is_empty());
        assert_eq!(canvas(8192.0, 2048.0, "8192", "2048", &At::NONE, &mut ws), (8192.0, 2048.0));
        assert!(ws.is_empty());
        assert_eq!(canvas(8192.0, 2049.0, "8192", "2049", &At::NONE, &mut ws), (8192.0, 2048.0));
        assert_eq!(ws.len(), 1);
        assert_eq!(canvas(8193.0, 1.0, "8193", "1", &At::NONE, &mut ws), (8192.0, 1.0));
        assert_eq!(canvas(0.0, 0.0, "0", "0", &At::NONE, &mut ws), (1.0, 1.0));
    }

    #[test]
    fn scale_limits() {
        let mut ws = w();
        assert_eq!(clamp_scale(2.0, "2", &At::NONE, &mut ws), 2.0);
        assert_eq!(clamp_scale(16.5, "16.5", &At::NONE, &mut ws), 16.0);
        assert_eq!(clamp_scale(0.01, "0.01", &At::NONE, &mut ws), 0.05);
        assert_eq!(clamp_scale(f64::NAN, "nan", &At::NONE, &mut ws), 1.0);
        assert_eq!(clamp_scale(f64::INFINITY, "inf", &At::NONE, &mut ws), 1.0);
        assert_eq!(ws.len(), 4);
    }

    #[test]
    fn pixel_cap_reduces_scale() {
        let mut ws = w();
        assert_eq!(fit_pixels(1000.0, 1000.0, 2.0, &At::NONE, &mut ws), 2.0);
        assert!(ws.is_empty());
        let s = fit_pixels(8000.0, 2000.0, 16.0, &At::NONE, &mut ws);
        assert!(s < 16.0 && (8000.0 * s) * (2000.0 * s) <= MAX_PIXELS);
        assert_eq!(ws.len(), 1);
    }
}
