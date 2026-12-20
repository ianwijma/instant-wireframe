//! Layout: where every item sits on the canvas (after grid scaling, corner
//! normalisation and docking). `render` takes all its rectangles from here, so
//! the picture and `check` always agree.

use crate::limits::{self, fmt_num, warn_d, At};
use crate::parser::{Doc, Item, Warning, POINT};
use crate::render::unescape;
use crate::style::{has_style, lookup, Style};

/// Measures text: `(text, font family, size in px, bold)` gives the width in px.
pub type Measure<'a> = &'a dyn Fn(&str, &str, f64, bool) -> f64;

/// Estimated glyph advance per em, used when no font is available: 7.5 px at 13 px
/// (the factor the image-placeholder tag has always used).
pub const EST_EM: f64 = 7.5 / 13.0;
/// The same estimate in the `blocks` style, where text is drawn as bars of 0.5 em per character.
pub const EST_EM_BLOCKS: f64 = 0.5;

/// One item placed on the canvas.
#[derive(Clone, Debug)]
pub struct Entry {
    /// Index in `Doc::items` (source order).
    pub index: usize,
    pub op: String,
    /// The included file it was written in (`None` = the top file).
    pub file: Option<String>,
    pub line: usize,
    pub stmt: String,
    /// Unescaped label, cut to 120 characters.
    pub label: String,
    /// `[x1, y1, x2, y2]` in canvas px. Box commands: the normalised box (at least 1 px).
    /// Point commands (`t n h`): the estimated text box. `l`/`a`: the bounding box.
    pub rect: [f64; 4],
    /// What the renderer draws with: the same as `rect` for boxes; for `l`/`a` the
    /// two end points as written; for point commands `[x, y, x, y]`.
    pub geom: [f64; 4],
    pub z: f64,
    /// A bar (`status nav tabs kbd`) without a rectangle: it takes the next free slot
    /// at the top or the bottom.
    pub docked: bool,
    /// `dim`/`blur`, anything painted after one, and `modal`/`sheet`/`toast`/`menu`/`tip`.
    pub overlay: bool,
    /// Could not be placed (missing numbers); not drawn.
    pub skipped: bool,
    /// Warnings found while placing (coordinate clamps, missing numbers), in order.
    pub warns: Vec<Warning>,
}

impl Entry {
    pub fn is_point(&self) -> bool {
        POINT.contains(&self.op.as_str())
    }
    pub fn is_line(&self) -> bool {
        self.op == "l" || self.op == "a"
    }
}

/// The canvas and every item in paint order (layer, then source order).
#[derive(Clone, Debug)]
pub struct Layout {
    pub style: &'static str,
    pub w: f64,
    pub h: f64,
    /// Default padding around the canvas for this style (the image is `w + 2 pad` wide).
    pub pad: f64,
    pub entries: Vec<Entry>,
}

/// The style a document is drawn in: the requested one if it exists, else the
/// document's own, else `clean`.
pub(crate) fn resolve(doc: &Doc, style: Option<&str>) -> (&'static str, Style) {
    let requested = match style {
        Some(s) if has_style(s) => Some(s),
        _ => None,
    };
    lookup(requested.or(doc.style.as_deref()).unwrap_or("clean"))
}

/// Lays the document out in `style` (the name of a style; anything unknown falls
/// back as in rendering). Text widths of point commands are estimated.
pub fn layout(doc: &Doc, style: &str) -> Layout {
    let (name, st) = resolve(doc, Some(style));
    layout_with(doc, name, &st, None)
}

/// A coordinate after grid scaling, kept within the coordinate limit.
fn coord(v: f64, scale: f64, it: &Item, warns: &mut Vec<Warning>) -> f64 {
    let s = v * scale;
    limits::clamp(s, -limits::MAX_COORD, limits::MAX_COORD, "coordinate", &fmt_num(s), &At { line: it.line, stmt: &it.stmt, file: it.file.as_deref(), seq: it.seq }, warns)
}

/// Width of `text` in px at `size` (already multiplied by the style's font scale).
pub(crate) fn text_width(text: &str, size: f64, bold: bool, st: &Style, measure: Option<Measure>) -> f64 {
    let t = if st.upper { text.to_uppercase() } else { text.to_string() };
    match measure {
        Some(m) => {
            let w = m(&t, st.font, size, bold);
            if w.is_finite() && w >= 0.0 {
                w
            } else {
                0.0
            }
        }
        None => {
            let em = if st.blocks { EST_EM_BLOCKS } else { EST_EM };
            let chars = t.encode_utf16().count() as f64;
            if st.blocks {
                // the text bar is never narrower than one em
                f64::max(size, chars * size * em)
            } else {
                chars * size * em
            }
        }
    }
}

fn short_label(s: String) -> String {
    if s.chars().count() > 120 {
        let head: String = s.chars().take(117).collect();
        format!("{}...", head)
    } else {
        s
    }
}

pub(crate) fn layout_with(doc: &Doc, name: &'static str, st: &Style, measure: Option<Measure>) -> Layout {
    let w_ = doc.w.clamp(1.0, limits::MAX_SIDE);
    let h_ = doc.h.clamp(1.0, limits::MAX_SIDE);
    let sx = if doc.gx != 0.0 && doc.gx.is_finite() { w_ / doc.gx } else { 1.0 };
    let sy = if doc.gy != 0.0 && doc.gy.is_finite() { h_ / doc.gy } else { 1.0 };
    let mut top = 0.0;
    let mut bot = h_;
    let mut after_dim = false;

    let mut order: Vec<usize> = (0..doc.items.len()).collect();
    order.sort_by(|&a, &b| {
        let (a, b) = (&doc.items[a], &doc.items[b]);
        a.z.partial_cmp(&b.z).unwrap_or(std::cmp::Ordering::Equal).then(a.n.cmp(&b.n))
    });

    let mut entries = Vec::with_capacity(order.len());
    for index in order {
        let it = &doc.items[index];
        let at = At { line: it.line, stmt: &it.stmt, file: it.file.as_deref(), seq: it.seq };
        let mut warns: Vec<Warning> = Vec::new();
        let mut e = Entry {
            index,
            op: it.op.clone(),
            file: it.file.clone(),
            line: it.line,
            stmt: it.stmt.clone(),
            label: short_label(unescape(&it.label)),
            rect: [0.0; 4],
            geom: [0.0; 4],
            z: it.z,
            docked: false,
            overlay: false,
            skipped: false,
            warns: Vec::new(),
        };
        if it.op == "dim" || it.op == "blur" {
            e.rect = [0.0, 0.0, w_, h_];
            e.geom = e.rect;
            e.overlay = true;
            after_dim = true;
            entries.push(e);
            continue;
        }
        e.overlay = after_dim || matches!(it.op.as_str(), "modal" | "sheet" | "toast" | "menu" | "tip");
        if POINT.contains(&it.op.as_str()) {
            if it.nums.len() < 2 {
                let word = it.stmt.split_whitespace().next().unwrap_or("");
                warn_d(&mut warns, &at, "needs x y", word, "needs x and y", Some(format!("the form is `{} x y text`", word)));
                e.skipped = true;
            } else {
                let x = coord(it.nums[0], sx, it, &mut warns);
                let y = coord(it.nums[1], sy, it, &mut warns);
                let size = it.size.unwrap_or(if it.op == "h" { 24.0 } else if it.op == "n" { 12.0 } else { 15.0 });
                let eff = size * st.fs;
                let bold = it.has("b") || it.op == "h";
                let tw = text_width(&unescape(&it.label), eff, bold, st, measure);
                let x0 = if it.has("c") {
                    x - tw / 2.0
                } else if it.has("r") {
                    x - tw
                } else {
                    x
                };
                e.geom = [x, y, x, y];
                e.rect = [x0, y, x0 + tw, y + eff];
            }
            e.warns = warns;
            entries.push(e);
            continue;
        }
        let docked = matches!(it.op.as_str(), "status" | "nav" | "tabs" | "kbd") && it.nums.len() != 4;
        let boxed: Option<[f64; 4]> = if it.nums.len() == 4 {
            Some([
                coord(it.nums[0], sx, it, &mut warns),
                coord(it.nums[1], sy, it, &mut warns),
                coord(it.nums[2], sx, it, &mut warns),
                coord(it.nums[3], sy, it, &mut warns),
            ])
        } else {
            match it.op.as_str() {
                "status" => {
                    let y1 = top;
                    top += 44.0;
                    Some([0.0, y1, w_, top])
                }
                "nav" => {
                    let y1 = top;
                    top += 52.0;
                    Some([0.0, y1, w_, top])
                }
                "tabs" => {
                    bot -= 72.0;
                    Some([0.0, bot, w_, bot + 72.0])
                }
                "kbd" => {
                    bot -= 260.0;
                    Some([0.0, bot, w_, bot + 260.0])
                }
                "sheet" => Some([0.0, h_ * 0.55, w_, h_]),
                "modal" => {
                    let w = f64::min(w_ - 48.0, 340.0).max(1.0);
                    let h = 190.0;
                    Some([(w_ - w) / 2.0, (h_ - h) / 2.0, (w_ + w) / 2.0, (h_ + h) / 2.0])
                }
                "toast" => {
                    let w = f64::min(w_ - 64.0, 320.0).max(1.0);
                    Some([(w_ - w) / 2.0, bot - 60.0, (w_ + w) / 2.0, bot - 16.0])
                }
                _ => None,
            }
        };
        let Some([mut x1, mut y1, mut x2, mut y2]) = boxed else {
            let word = it.stmt.split_whitespace().next().unwrap_or("");
            warn_d(&mut warns, &at, "needs x1 y1 x2 y2", word, "needs 4 numbers", Some(format!("the form is `{} x1 y1 x2 y2`", word)));
            e.skipped = true;
            e.warns = warns;
            entries.push(e);
            continue;
        };
        e.docked = docked;
        if it.op == "l" || it.op == "a" {
            e.geom = [x1, y1, x2, y2];
            e.rect = [x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2)];
        } else {
            if x1 > x2 {
                std::mem::swap(&mut x1, &mut x2);
            }
            if y1 > y2 {
                std::mem::swap(&mut y1, &mut y2);
            }
            // a zero-size box is drawn at least 1 px
            if x2 - x1 < 1.0 {
                x2 = x1 + 1.0;
            }
            if y2 - y1 < 1.0 {
                y2 = y1 + 1.0;
            }
            e.geom = [x1, y1, x2, y2];
            e.rect = e.geom;
        }
        e.warns = warns;
        entries.push(e);
    }
    let pad = if st.dims { 38.0 } else { 20.0 };
    Layout { style: name, w: w_, h: h_, pad, entries }
}
