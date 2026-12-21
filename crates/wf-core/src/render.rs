//! Renderer. Every item draws with its own wobble stream (see `item_seed`),
//! so adding or removing an item never changes the strokes of the others.

use crate::diagnostic::did_you_mean;
use crate::icons;
use crate::limits::{self, fmt_num, shorten, warn_d, At, MAX_LOOP};
use crate::layout::layout_with;
use crate::parser::{parse, parse_with, Doc, Item, Resolve, Warning, COLORS};
use crate::style::{has_style, lookup, style_names, Style, MONO, SANS};
use std::collections::HashMap;

/// The help for an unknown style name: the closest one, if there is one.
fn style_help(name: &str) -> Option<String> {
    did_you_mean(name, style_names())
}

/// Most tiles in one style sheet (a `-s a,b,c,...` list is cut here).
const MAX_SHEET_TILES: usize = 100;

#[derive(Clone, Debug, Default)]
pub struct Opts {
    pub style: Option<String>,
    pub seed: Option<f64>,
    pub scale: Option<f64>,
    pub pad: Option<f64>,
    pub id: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct SheetOpts {
    pub styles: Option<Vec<String>>,
    pub seed: Option<f64>,
    pub scale: Option<f64>,
    pub cols: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Rendered {
    pub svg: String,
    pub width: f64,
    pub height: f64,
    pub warnings: Vec<Warning>,
    pub style: String,
}

// ---- number helpers -------------------------------------------------------

/// A number as printed in the SVG (no exponent forms, `-0` is `0`, never NaN or inf).
fn n(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        "0".to_string()
    } else {
        format!("{}", v)
    }
}

/// Round half up (towards +infinity).
fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// Rounds to one decimal, half up.
pub fn f1(v: f64) -> f64 {
    js_round(v * 10.0) / 10.0
}

/// `f1(v)` as text.
fn f(v: f64) -> String {
    n(f1(v))
}

/// `a`, or `b` when `a` is missing, zero or NaN.
fn or_num(a: Option<f64>, b: f64) -> f64 {
    match a {
        Some(v) if v != 0.0 && !v.is_nan() => v,
        _ => b,
    }
}

/// `fg` at `a` over `bg`, both `#rrggbb`. Anything else returns `fg`.
fn blend(fg: &str, bg: &str, a: f64) -> String {
    let rgb = |s: &str| -> Option<[f64; 3]> {
        if s.len() != 7 || !s.starts_with('#') {
            return None;
        }
        let p = |i: usize| u8::from_str_radix(&s[1 + i * 2..3 + i * 2], 16).ok().map(f64::from);
        Some([p(0)?, p(1)?, p(2)?])
    };
    match (rgb(fg), rgb(bg)) {
        (Some(f), Some(b)) => {
            let m = |i: usize| (f[i] * a + b[i] * (1.0 - a)).round() as u8;
            format!("#{:02x}{:02x}{:02x}", m(0), m(1), m(2))
        }
        _ => fg.to_string(),
    }
}

/// Text length in UTF-16 units (the width estimate counts these).
fn jslen(s: &str) -> f64 {
    s.encode_utf16().count() as f64
}

/// Escapes text for SVG content and attribute values.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Removes the backslash of the six escapes `\# \" \; \| \* \\`. Any other
/// backslash is kept and drawn.
pub(crate) fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\\' {
            if let Some(&nx) = it.peek() {
                if matches!(nx, '#' | '"' | ';' | '|' | '*' | '\\') {
                    out.push(nx);
                    it.next();
                    continue;
                }
            }
        }
        out.push(c);
    }
    out
}

/// Integer part of a seed as u32 bits (wraps, never fails).
fn to_u32(v: f64) -> u32 {
    if !v.is_finite() {
        0
    } else {
        v.trunc().rem_euclid(4294967296.0) as u32
    }
}

/// FNV-1a 64 over `bytes`, folded to 32 bits.
fn fnv32(bytes: &[u8]) -> u32 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    ((h >> 32) ^ (h & 0xffff_ffff)) as u32
}

/// The identity of an item for its wobble: command, numbers, raw label, flags.
fn item_key(it: &Item) -> Vec<u8> {
    let mut k: Vec<u8> = Vec::new();
    k.extend(it.op.as_bytes());
    k.push(0xff);
    for v in &it.nums {
        k.extend(v.to_bits().to_le_bytes());
    }
    k.push(0xff);
    k.extend(it.label.as_bytes());
    k.push(0xff);
    for fl in &it.flags {
        k.extend(fl.as_bytes());
        k.push(b',');
    }
    k.push(0xff);
    for o in [it.size, it.pct, it.count, it.rad, Some(it.z)] {
        k.extend(o.unwrap_or(f64::NAN).to_bits().to_le_bytes());
    }
    if let Some(c) = &it.color {
        k.extend(c.as_bytes());
    }
    k
}

/// The wobble seed of one item: FNV-1a over seed, item identity and `k`, the
/// number of earlier items that are exactly the same.
fn item_seed(seed: u32, key: &[u8], k: usize) -> u32 {
    let mut bytes = seed.to_le_bytes().to_vec();
    bytes.extend(key);
    bytes.extend((k as u64).to_le_bytes());
    fnv32(&bytes)
}

// ---- PRNG ----------------------------------------------------------------

/// mulberry32.
pub struct Mulberry(u32);

impl Mulberry {
    pub fn new(seed: u32) -> Self {
        Mulberry(seed)
    }
    pub fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
}

// ---- drawing -------------------------------------------------------------

#[derive(Clone, Copy, Default)]
struct O<'a> {
    fill: Option<&'a str>,
    stroke: Option<&'a str>,
    sw: Option<f64>,
    dash: Option<&'a str>,
    r: Option<f64>,
    solid: bool,
    size: Option<f64>,
    anchor: Option<&'a str>,
    bold: bool,
    color: Option<&'a str>,
}

pub(crate) struct Part {
    pub(crate) on: bool,
    pub(crate) t: String,
}

/// Splits a raw label on unescaped `|`. An unescaped leading `*` marks the
/// active part. Returns the parts (at most 100) and whether some were dropped.
pub(crate) fn parts_of(label: &str) -> (Vec<Part>, bool) {
    if label.is_empty() {
        return (vec![], false);
    }
    let b = label.as_bytes();
    let mut pieces: Vec<&str> = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < b.len() {
        if b[i] == b'\\' {
            i += 2;
            continue;
        }
        if b[i] == b'|' {
            pieces.push(&label[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    pieces.push(&label[start.min(label.len())..]);
    let dropped = pieces.len() > limits::MAX_PARTS;
    let parts = pieces
        .into_iter()
        .take(limits::MAX_PARTS)
        .map(|p| p.trim())
        .map(|p| Part { on: p.starts_with('*'), t: unescape(p.strip_prefix('*').unwrap_or(p)) })
        .collect();
    (parts, dropped)
}

fn stroke_attr(c: &str, sw: f64, dash: Option<&str>) -> String {
    let d = match dash {
        Some(d) if !d.is_empty() => format!(" stroke-dasharray=\"{}\"", d),
        _ => String::new(),
    };
    format!(
        "fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{}",
        c,
        n(sw),
        d
    )
}

struct Ctx {
    st: Style,
    rng: Mulberry,
    /// Wobble scale: 1 everywhere, smaller only while a small icon part is drawn.
    wob: f64,
    out: Vec<String>,
    line_ink: &'static str,
    shape_ink: &'static str,
}

#[derive(Clone, Copy)]
enum Dir {
    Down,
    Left,
    Right,
}

impl Ctx {
    fn jit(&mut self, a: f64) -> f64 {
        (self.rng.next_f64() - 0.5) * 2.0 * a * self.st.rough * self.wob
    }

    fn seg(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) -> String {
        if self.st.rough == 0.0 {
            return format!("M{} {}L{} {}", f(x1), f(y1), f(x2), f(y2));
        }
        let mut len = (x2 - x1).hypot(y2 - y1);
        if len == 0.0 {
            len = 1.0;
        }
        let a = f64::min(1.0, len / 60.0);
        let nx = -(y2 - y1) / len;
        let ny = (x2 - x1) / len;
        let bow = self.jit(1.6 * a);
        let ax = x1 + self.jit(a);
        let ay = y1 + self.jit(a);
        let mx = (x1 + x2) / 2.0 + nx * bow + self.jit(a);
        let my = (y1 + y2) / 2.0 + ny * bow + self.jit(a);
        let bx = x2 + self.jit(a);
        let by = y2 + self.jit(a);
        format!("M{} {}Q{} {} {} {}", f(ax), f(ay), f(mx), f(my), f(bx), f(by))
    }

    fn l(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, o: O) {
        let c = o.stroke.unwrap_or(self.line_ink);
        let sw = or_num(o.sw, or_num(Some(self.st.sw), 1.5));
        let mut d = self.seg(x1, y1, x2, y2);
        if self.st.rough != 0.0 && self.st.double {
            d += &self.seg(x1, y1, x2, y2);
        }
        self.out.push(format!("<path d=\"{}\" {}/>", d, stroke_attr(c, sw, o.dash)));
    }

    /// A polyline as one path (closed with `close`); rough styles wobble each segment.
    fn pl(&mut self, pts: &[(f64, f64)], close: bool, stroke: &str, sw: f64) {
        if pts.len() < 2 {
            return;
        }
        let mut d = String::new();
        for _ in 0..(if self.st.rough != 0.0 && self.st.double { 2 } else { 1 }) {
            if self.st.rough == 0.0 {
                for (i, p) in pts.iter().enumerate() {
                    d += &format!("{}{} {}", if i == 0 { "M" } else { "L" }, f(p.0), f(p.1));
                }
                if close {
                    d += "Z";
                }
            } else {
                for w in pts.windows(2) {
                    d += &self.seg(w[0].0, w[0].1, w[1].0, w[1].1);
                }
                if close {
                    d += &self.seg(pts[pts.len() - 1].0, pts[pts.len() - 1].1, pts[0].0, pts[0].1);
                }
            }
        }
        self.out.push(format!("<path d=\"{}\" {}/>", d, stroke_attr(stroke, sw, None)));
    }

    /// A filled triangle or polygon with no outline.
    fn poly(&mut self, pts: &[(f64, f64)], fill: &str) {
        let p: Vec<String> = pts.iter().map(|p| format!("{},{}", f(p.0), f(p.1))).collect();
        self.out.push(format!("<polygon points=\"{}\" fill=\"{}\"/>", p.join(" "), fill));
    }

    /// A named icon: the glyph strokes scaled to the box (a small inset, centred).
    fn icon(&mut self, prims: &[icons::P], x1: f64, y1: f64, w: f64, h: f64, ink: &str) {
        let s = f64::min(w, h) * 0.92;
        let k = s / 24.0;
        let ox = x1 + (w - s) / 2.0;
        let oy = y1 + (h - s) / 2.0;
        let sw = if self.st.blocks { 2.5 } else { self.st.sw };
        let map = |p: &(f64, f64)| (ox + p.0 * k, oy + p.1 * k);
        for p in prims {
            match p {
                icons::P::Line(v) => self.pl(&v.iter().map(map).collect::<Vec<_>>(), false, ink, sw),
                icons::P::Poly(v) => self.pl(&v.iter().map(map).collect::<Vec<_>>(), true, ink, sw),
                icons::P::Circle(cx, cy, r) => {
                    let (cx, cy) = map(&(*cx, *cy));
                    // the wobble follows the radius: a small circle must stay a circle
                    self.wob = f64::min(1.0, r * k / 30.0);
                    self.e(cx, cy, r * k, r * k, O { stroke: Some(ink), sw: Some(sw), ..O::default() });
                    self.wob = 1.0;
                }
                icons::P::Dot(cx, cy, r) => {
                    let (cx, cy) = map(&(*cx, *cy));
                    // a round-capped stroke of no length is a steady dot in every style
                    let rr = f64::max(r * k, sw * 0.75);
                    self.pl(&[(cx, cy), (cx + 0.01, cy)], false, ink, rr * 2.0);
                }
                icons::P::Rect(ax, ay, bx, by, r) => {
                    let (ax, ay) = map(&(*ax, *ay));
                    let (bx, by) = map(&(*bx, *by));
                    self.wob = f64::min(1.0, f64::min((bx - ax).abs(), (by - ay).abs()) / 28.0);
                    self.r(ax, ay, bx, by, O { r: Some(r * k), stroke: Some(ink), sw: Some(sw), ..O::default() });
                    self.wob = 1.0;
                }
            }
        }
    }

    /// `pt` helper of the rough rect outline.
    fn pt(&mut self, x: f64, y: f64, a: f64) -> String {
        let jx = self.jit(a);
        let px = f(x + jx);
        let jy = self.jit(a);
        let py = f(y + jy);
        format!("{} {}", px, py)
    }

    fn edge(&mut self, xa: f64, ya: f64, xb: f64, yb: f64) -> String {
        let m = self.pt((xa + xb) / 2.0, (ya + yb) / 2.0, 1.4);
        let e = self.pt(xb, yb, 0.7);
        format!("Q{} {}", m, e)
    }

    fn r(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, o: O) {
        let st = self.st;
        let fill = o.fill.unwrap_or("none");
        let stroke = o.stroke.unwrap_or(self.shape_ink);
        // corners in order: no negative width or height ever reaches the SVG
        let (x1, x2) = if x1 > x2 { (x2, x1) } else { (x1, x2) };
        let (y1, y2) = if y1 > y2 { (y2, y1) } else { (y1, y2) };
        let w = x2 - x1;
        let h = y2 - y1;
        let r = f64::max(0.0, o.r.unwrap_or(st.radius).min(w / 2.0).min(h / 2.0));
        let sw = or_num(o.sw, st.sw);
        let rx = if r != 0.0 { format!(" rx=\"{}\"", f(r)) } else { String::new() };
        if st.rough != 0.0 {
            if fill != "none" {
                if st.hachure && !o.solid && r < h / 3.0 {
                    let mut d = String::new();
                    let mut k = 6.0;
                    // the step is widened so a huge box stays within MAX_LOOP strokes
                    let step = f64::max(6.0, (w + h) / MAX_LOOP as f64);
                    while k < w + h {
                        let (ax, ay) = if k <= w { (x1 + k, y1) } else { (x2, y1 + k - w) };
                        let (bx, by) = if k <= h { (x1, y1 + k) } else { (x1 + k - h, y2) };
                        d += &self.seg(ax, ay, bx, by);
                        k += step;
                    }
                    self.out.push(format!("<path d=\"{}\" {}/>", d, stroke_attr(fill, 1.0, None)));
                } else {
                    self.out.push(format!(
                        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"{} fill=\"{}\"/>",
                        f(x1),
                        f(y1),
                        f(w),
                        f(h),
                        rx,
                        fill
                    ));
                }
            }
            if stroke != "none" && sw != 0.0 {
                let mut d = String::new();
                for _ in 0..(if st.double { 2 } else { 1 }) {
                    if r > 1.0 {
                        d += "M";
                        d += &self.pt(x1 + r, y1, 0.7);
                        d += &self.edge(x1 + r, y1, x2 - r, y1);
                        d += "Q";
                        d += &self.pt(x2, y1, 0.5);
                        d += " ";
                        d += &self.pt(x2, y1 + r, 0.7);
                        d += &self.edge(x2, y1 + r, x2, y2 - r);
                        d += "Q";
                        d += &self.pt(x2, y2, 0.5);
                        d += " ";
                        d += &self.pt(x2 - r, y2, 0.7);
                        d += &self.edge(x2 - r, y2, x1 + r, y2);
                        d += "Q";
                        d += &self.pt(x1, y2, 0.5);
                        d += " ";
                        d += &self.pt(x1, y2 - r, 0.7);
                        d += &self.edge(x1, y2 - r, x1, y1 + r);
                        d += "Q";
                        d += &self.pt(x1, y1, 0.5);
                        d += " ";
                        d += &self.pt(x1 + r, y1, 0.9);
                    } else {
                        d += &self.seg(x1, y1, x2, y1);
                        d += &self.seg(x2, y1, x2, y2);
                        d += &self.seg(x2, y2, x1, y2);
                        d += &self.seg(x1, y2, x1, y1);
                    }
                }
                self.out.push(format!("<path d=\"{}\" {}/>", d, stroke_attr(stroke, sw, o.dash)));
            }
            return;
        }
        let s = if stroke != "none" && sw != 0.0 {
            let dash = match o.dash {
                Some(d) if !d.is_empty() => format!(" stroke-dasharray=\"{}\"", d),
                _ => String::new(),
            };
            format!(" stroke=\"{}\" stroke-width=\"{}\"{}", stroke, n(sw), dash)
        } else {
            String::new()
        };
        self.out.push(format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"{} fill=\"{}\"{}/>",
            f(x1),
            f(y1),
            f(w),
            f(h),
            rx,
            fill,
            s
        ));
    }

    fn e(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, o: O) {
        let st = self.st;
        let fill = o.fill.unwrap_or("none");
        let stroke = o.stroke.unwrap_or(self.shape_ink);
        let sw = or_num(o.sw, st.sw);
        let s = if stroke != "none" && sw != 0.0 {
            format!(" stroke=\"{}\" stroke-width=\"{}\"", stroke, n(sw))
        } else {
            String::new()
        };
        let passes = if st.rough != 0.0 && st.double && stroke != "none" { 2 } else { 1 };
        for p in 0..passes {
            let rot = if st.rough != 0.0 {
                let a = self.jit(4.0);
                format!(" transform=\"rotate({} {} {})\"", f(a), f(cx), f(cy))
            } else {
                String::new()
            };
            let ex = cx + self.jit(0.8);
            let ey = cy + self.jit(0.8);
            let erx = f64::max(0.5, rx + self.jit(1.0));
            let ery = f64::max(0.5, ry + self.jit(1.0));
            self.out.push(format!(
                "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"{}\"{}{}/>",
                f(ex),
                f(ey),
                f(erx),
                f(ery),
                if p > 0 { "none" } else { fill },
                s,
                rot
            ));
        }
    }

    /// y is the vertical centre of the text line
    fn t(&mut self, x: f64, y: f64, s: &str, o: O) {
        if s.is_empty() {
            return;
        }
        let st = self.st;
        let s = if st.upper { s.to_uppercase() } else { s.to_string() };
        let size = o.size.map_or(14.0, |v| v.max(1.0)) * st.fs;
        let anchor = o.anchor.unwrap_or("start");
        let color = o.color.unwrap_or(st.ink);
        if st.blocks {
            let w = f64::max(size, jslen(&s) * size * 0.5);
            let h = size * 0.55;
            let x0 = match anchor {
                "middle" => x - w / 2.0,
                "end" => x - w,
                _ => x,
            };
            self.out.push(format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{}\"/>",
                f(x0),
                f(y - h / 2.0),
                f(w),
                f(h),
                f(h / 2.0),
                color
            ));
            return;
        }
        self.out.push(format!(
            "<text x=\"{}\" y=\"{}\" font-size=\"{}\" text-anchor=\"{}\" fill=\"{}\"{}>{}</text>",
            f(x),
            f(y + size * 0.35),
            f(size),
            anchor,
            color,
            if o.bold { " font-weight=\"700\"" } else { "" },
            esc(&s)
        ));
    }

    fn greek(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, gap: Option<f64>) {
        let st = self.st;
        // the gap is widened so a huge area stays within MAX_LOOP lines
        let gap = f64::max(or_num(gap, f64::max(9.0, 13.0 * st.fs)), (y2 - y1) / MAX_LOOP as f64);
        let cnt = f64::max(1.0, ((y2 - y1) / gap).floor()) as i64;
        for i in 0..cnt {
            let y = y1 + gap * (i as f64 + 0.5);
            let xe = if i == cnt - 1 && cnt > 1 { x1 + (x2 - x1) * 0.6 } else { x2 };
            let sw = if st.blocks { 5.0 } else { f64::max(1.5, st.sw) };
            self.l(x1, y, xe, y, O { stroke: Some(st.mute), sw: Some(sw), ..O::default() });
        }
    }

    fn cross(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) {
        let o = O { stroke: Some(self.st.mute), sw: Some(1.0), ..O::default() };
        self.l(x1, y1, x2, y2, o);
        self.l(x2, y1, x1, y2, o);
    }

    fn chevron(&mut self, x: f64, y: f64, dir: Dir, c: Option<&str>) {
        let s = 4.0;
        let o = O { stroke: c, ..O::default() };
        match dir {
            Dir::Down => {
                self.l(x - s, y - s / 2.0, x, y + s / 2.0, o);
                self.l(x, y + s / 2.0, x + s, y - s / 2.0, o);
            }
            Dir::Left => {
                self.l(x + s / 2.0, y - s, x - s / 2.0, y, o);
                self.l(x - s / 2.0, y, x + s / 2.0, y + s, o);
            }
            Dir::Right => {
                self.l(x - s / 2.0, y - s, x + s / 2.0, y, o);
                self.l(x + s / 2.0, y, x - s / 2.0, y + s, o);
            }
        }
    }
}

pub fn render(src: &str, opts: &Opts) -> Rendered {
    render_doc(&parse(src), opts)
}

pub fn render_doc(doc: &Doc, opts: &Opts) -> Rendered {
    render_inner(doc, opts, limits::MAX_SVG)
}

pub(crate) fn render_inner(doc: &Doc, opts: &Opts, svg_cap: usize) -> Rendered {
    let mut warnings = doc.warnings.clone();
    let requested = match opts.style.as_deref() {
        Some(s) if has_style(s) => Some(s),
        Some(s) => {
            warn_d(&mut warnings, &At::NONE, format!("unknown style \"{}\"; valid: {}", shorten(s), style_names().join(", ")), "", "", style_help(s));
            None
        }
        None => None,
    };
    let requested = requested.or(doc.style.as_deref()).unwrap_or("clean");
    let (name, base) = lookup(requested);
    let st = base;
    let w_ = doc.w.clamp(1.0, limits::MAX_SIDE);
    let h_ = doc.h.clamp(1.0, limits::MAX_SIDE);
    let pad = match opts.pad {
        Some(p) if p.is_finite() => p.clamp(0.0, 1000.0),
        _ => {
            if st.dims {
                38.0
            } else {
                20.0
            }
        }
    };
    let uid = esc(&opts.id.clone().unwrap_or_else(|| name.to_string()));
    let seed = match opts.seed {
        Some(s) if s.is_finite() => s,
        Some(s) => {
            warn_d(&mut warnings, &At::NONE, format!("seed: you entered {}, using 7", fmt_num(s)), "", "", Some("use a finite number".to_string()));
            7.0
        }
        None => 7.0,
    };
    let seed32 = to_u32(seed);
    let mut c = Ctx {
        st,
        rng: Mulberry::new(seed32),
        wob: 1.0,
        out: Vec::new(),
        line_ink: if st.blocks { st.mute } else { st.ink },
        shape_ink: if st.blocks { "none" } else { st.ink },
    };
    let mut defs: Vec<String> = Vec::new();
    let mut dims_out: Vec<String> = Vec::new();

    // every rectangle comes from the layout: one source of truth with `check`
    let lay = layout_with(doc, name, &base, None);

    let mut same: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut seen = 0usize; // entries of c.out already counted
    let mut bytes = 0usize;
    let mut capped = false;

    for e in &lay.entries {
        let it = &doc.items[e.index];
        while seen < c.out.len() {
            bytes += c.out[seen].len();
            seen += 1;
        }
        if bytes > svg_cap {
            capped = true;
            break;
        }
        let at = At { line: it.line, stmt: &it.stmt, file: it.file.as_deref(), seq: it.seq };
        let (parts, dropped) = parts_of(&it.label);
        if dropped {
            warn_d(
                &mut warnings,
                &at,
                format!("parts: more than {} parts, the rest are dropped", limits::MAX_PARTS),
                "",
                "too many parts",
                Some(format!("use at most {} parts", limits::MAX_PARTS)),
            );
        }
        // placing warnings (coordinate clamps, missing numbers) come from the layout
        warnings.extend(e.warns.iter().cloned());
        let has = |fl: &str| it.has(fl);
        // colour flag: replaces ink, accent and strong for this item only
        let st = match it.color.as_deref().and_then(|cn| COLORS.iter().position(|x| *x == cn)) {
            Some(i) => {
                let col = base.colors[i];
                Style { ink: col, accent: col, strong: col, ..base }
            }
            None => base,
        };
        let colored = it.color.is_some();
        // fill behind a selected row, button or tab (the flag colour itself when coloured)
        let sel = st.sel();
        let key = item_key(it);
        let k = {
            let e = same.entry(key.clone()).or_insert(0);
            let k = *e;
            *e += 1;
            k
        };
        c.st = st;
        c.rng = Mulberry::new(item_seed(seed32, &key, k));
        c.line_ink = if st.blocks { st.mute } else { st.ink };
        c.shape_ink = if st.blocks { "none" } else { st.ink };
        let line_ink = c.line_ink;
        if it.op == "dim" {
            let op = match it.nums.first() {
                Some(v) => v / 100.0,
                None => st.dim,
            };
            c.out.push(format!(
                "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"#000\" opacity=\"{}\"/>",
                n(w_),
                n(h_),
                n(op)
            ));
            continue;
        }
        if it.op == "blur" {
            let id = format!("bl-{}-{}", uid, defs.len());
            defs.push(format!(
                "<filter id=\"{}\" x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" filterUnits=\"userSpaceOnUse\"><feGaussianBlur stdDeviation=\"{}\"/></filter>",
                id,
                n(w_),
                n(h_),
                n(it.nums.first().copied().unwrap_or(4.0).clamp(0.0, limits::BLUR_MAX))
            ));
            let inner = c.out.join("");
            c.out = vec![format!(
                "<g filter=\"url(#{})\"><rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"{}\"/>{}</g>",
                id,
                n(w_),
                n(h_),
                st.bg,
                inner
            )];
            seen = 0;
            bytes = 0;
            continue;
        }
        if e.is_point() {
            if e.skipped {
                continue;
            }
            let [x, y, _, _] = e.geom;
            let size = it.size.unwrap_or(if it.op == "h" { 24.0 } else if it.op == "n" { 12.0 } else { 15.0 });
            let anchor = if has("c") {
                "middle"
            } else if has("r") {
                "end"
            } else {
                "start"
            };
            let color = if it.op == "n" {
                st.accent
            } else if has("m") {
                st.mute
            } else {
                st.ink
            };
            c.t(
                x,
                y + (size * st.fs) / 2.0,
                &unescape(&it.label),
                O { size: Some(size), anchor: Some(anchor), bold: has("b") || it.op == "h", color: Some(color), ..O::default() },
            );
            continue;
        }
        if e.skipped {
            continue;
        }
        // boxes are already normalised (at least 1 px); `l` and `a` keep their end points
        let [x1, y1, x2, y2] = e.geom;
        let line = e.is_line();
        let w = x2 - x1;
        let h = y2 - y1;
        let cx = (x1 + x2) / 2.0;
        let cy = (y1 + y2) / 2.0;
        let dash = if has("d") { Some("6 4") } else { None };
        let r = it.rad;
        let fill_of: &str = if has("f") {
            st.strong
        } else if has("o") || st.blocks {
            st.surface
        } else {
            "none"
        };
        let label_text = unescape(&it.label);
        let label = label_text.as_str();
        // only an unescaped leading `*` is active
        let on_star = it.label.starts_with('*');
        let nolabel_text = unescape(it.label.strip_prefix('*').unwrap_or(&it.label));
        let nolabel_star = nolabel_text.as_str();
        let mid = O { anchor: Some("middle"), ..O::default() };
        match it.op.as_str() {
            "b" => {
                c.r(x1, y1, x2, y2, O { fill: Some(fill_of), dash, r, solid: has("o"), ..O::default() });
                // text on a coloured fill uses the button text colour
                let tc = if colored && has("f") { Some(st.btn_text) } else { None };
                c.t(cx, cy, label, O { color: tc, size: it.size, ..mid });
            }
            "i" | "video" => {
                let fill = if st.blocks { st.strong } else { fill_of };
                c.r(x1, y1, x2, y2, O { fill: Some(fill), dash, r, ..O::default() });
                if !st.blocks {
                    c.cross(x1, y1, x2, y2);
                }
                if it.op == "video" {
                    let s = f64::min(w, h) * 0.14;
                    c.e(cx, cy, s * 1.6, s * 1.6, O { fill: Some(st.surface), ..O::default() });
                    c.out.push(format!(
                        "<path d=\"M{} {}L{} {}L{} {}Z\" fill=\"{}\"/>",
                        f(cx - s * 0.5),
                        f(cy - s * 0.8),
                        f(cx + s * 0.9),
                        f(cy),
                        f(cx - s * 0.5),
                        f(cy + s * 0.8),
                        st.ink
                    ));
                } else if !label.is_empty() && !st.blocks {
                    let tw = jslen(label) * 7.5 * st.fs + 12.0;
                    c.out.push(format!(
                        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"20\" fill=\"{}\"/>",
                        f(cx - tw / 2.0),
                        f(cy - 10.0),
                        f(tw),
                        st.bg
                    ));
                    c.t(cx, cy, label, O { anchor: Some("middle"), size: Some(13.0), color: Some(st.mute), ..O::default() });
                }
            }
            "o" | "av" => {
                let fill = if has("f") || it.op == "av" { st.strong } else { "none" };
                c.e(cx, cy, w / 2.0, h / 2.0, O { fill: Some(fill), ..O::default() });
                let tc = if colored && fill != "none" { Some(st.btn_text) } else { None };
                c.t(cx, cy, label, O { anchor: Some("middle"), size: Some(f64::min(14.0, h * 0.4)), bold: true, color: tc, ..O::default() });
            }
            "p" => c.greek(x1, y1, x2, y2, None),
            "l" => c.l(x1, y1, x2, y2, O { dash, stroke: if st.blocks && colored { Some(st.ink) } else { None }, ..O::default() }),
            "a" => {
                // blocks draws lines in the muted tone, so a colour flag must be applied by hand
                let stroke = if has("n") { Some(st.accent) } else if st.blocks && colored { Some(st.ink) } else { None };
                c.l(x1, y1, x2, y2, O { dash, stroke, ..O::default() });
                let ang = (y2 - y1).atan2(x2 - x1);
                let s = 9.0;
                for d in [-0.45, 0.45] {
                    c.l(x2, y2, x2 - s * (ang + d).cos(), y2 - s * (ang + d).sin(), O { stroke, ..O::default() });
                }
            }
            "btn" => {
                if has("s") {
                    c.r(
                        x1,
                        y1,
                        x2,
                        y2,
                        O { r, stroke: Some(if st.blocks { "none" } else { st.accent }), fill: Some(if st.blocks { st.strong } else { "none" }), ..O::default() },
                    );
                    // in blocks the secondary button is filled, so a coloured one needs light text
                    let tc = if colored && st.blocks { st.btn_text } else { st.accent };
                    c.t(cx, cy, label, O { anchor: Some("middle"), bold: true, color: Some(tc), ..O::default() });
                } else {
                    c.r(
                        x1,
                        y1,
                        x2,
                        y2,
                        O { r, fill: Some(st.accent), stroke: Some(if st.blocks { "none" } else { st.accent }), solid: true, ..O::default() },
                    );
                    c.t(cx, cy, label, O { anchor: Some("middle"), bold: true, color: Some(st.btn_text), ..O::default() });
                }
            }
            "in" => {
                c.r(x1, y1, x2, y2, O { r, fill: Some(if st.blocks { st.surface } else { "none" }), ..O::default() });
                c.t(x1 + 12.0, cy, label, O { color: Some(st.mute), ..O::default() });
            }
            "search" => {
                c.r(x1, y1, x2, y2, O { r: Some(h / 2.0), fill: Some(if st.blocks { st.surface } else { "none" }), ..O::default() });
                // blocks has stroke width 0, but the handle line keeps 1.5: give the lens the same
                let lens_sw = if st.blocks { Some(1.5) } else { None };
                c.e(x1 + h / 2.0 + 2.0, cy - 1.0, 5.0, 5.0, O { stroke: Some(line_ink), sw: lens_sw, ..O::default() });
                c.l(x1 + h / 2.0 + 6.0, cy + 3.0, x1 + h / 2.0 + 10.0, cy + 7.0, O::default());
                c.t(x1 + h / 2.0 + 18.0, cy, if label.is_empty() { "Search" } else { label }, O { color: Some(st.mute), ..O::default() });
            }
            "chk" | "radio" => {
                let s = f64::min(h, 18.0);
                let on = has("on") || on_star;
                if it.op == "chk" {
                    c.r(
                        x1,
                        cy - s / 2.0,
                        x1 + s,
                        cy + s / 2.0,
                        // blocks has no outlines: an off box is a surface block, so it stays visible
                        O {
                            r: Some(3.0),
                            fill: Some(if !st.blocks { "none" } else if on { st.accent } else { st.surface }),
                            stroke: Some(line_ink),
                            ..O::default()
                        },
                    );
                    if on {
                        // in blocks the box is filled with the accent, so the mark is light
                        let o = O { stroke: Some(if st.blocks { st.btn_text } else { st.accent }), sw: Some(f64::max(2.0, st.sw)), ..O::default() };
                        c.l(x1 + s * 0.22, cy, x1 + s * 0.42, cy + s * 0.22, o);
                        c.l(x1 + s * 0.42, cy + s * 0.22, x1 + s * 0.8, cy - s * 0.25, o);
                    }
                } else {
                    c.e(
                        x1 + s / 2.0,
                        cy,
                        s / 2.0,
                        s / 2.0,
                        O { fill: Some(if st.blocks { st.surface } else { "none" }), stroke: Some(line_ink), ..O::default() },
                    );
                    if on {
                        c.e(x1 + s / 2.0, cy, s / 4.0, s / 4.0, O { fill: Some(st.accent), stroke: Some("none"), ..O::default() });
                    }
                }
                c.t(x1 + s + 9.0, cy, nolabel_star, O::default());
            }
            "tog" => {
                let on = has("on") || on_star;
                let tw = 38.0;
                let th = 22.0;
                c.t(x1, cy, nolabel_star, O::default());
                c.r(
                    x2 - tw,
                    cy - th / 2.0,
                    x2,
                    cy + th / 2.0,
                    O {
                        r: Some(th / 2.0),
                        // the off track keeps its normal colour
                        fill: Some(if on { st.accent } else { base.strong }),
                        stroke: Some(if st.blocks {
                            "none"
                        } else if on {
                            st.accent
                        } else {
                            st.ink
                        }),
                        solid: true,
                        ..O::default()
                    },
                );
                c.e(
                    if on { x2 - th / 2.0 } else { x2 - tw + th / 2.0 },
                    cy,
                    th / 2.0 - 3.5,
                    th / 2.0 - 3.5,
                    O { fill: Some(st.surface), stroke: Some("none"), ..O::default() },
                );
            }
            "slider" => {
                let px = x1 + (w * it.pct.unwrap_or(50.0)) / 100.0;
                c.l(x1, cy, x2, cy, O { stroke: Some(st.mute), sw: Some(3.0), ..O::default() });
                c.l(x1, cy, px, cy, O { stroke: Some(st.accent), sw: Some(3.0), ..O::default() });
                c.e(px, cy, 8.0, 8.0, O { fill: Some(st.surface), stroke: Some(line_ink), ..O::default() });
            }
            "prog" => {
                let px = x1 + (w * it.pct.unwrap_or(50.0)) / 100.0;
                c.r(x1, y1, x2, y2, O { r: Some(h / 2.0), fill: Some(base.strong), stroke: Some("none"), solid: true, ..O::default() });
                c.r(x1, y1, px, y2, O { r: Some(h / 2.0), fill: Some(st.accent), stroke: Some("none"), solid: true, ..O::default() });
            }
            "list" => {
                let cnt = if parts.is_empty() { it.count.unwrap_or(4.0) as usize } else { parts.len() };
                let rh = if cnt > 0 { h / cnt as f64 } else { 0.0 };
                for i in 0..cnt {
                    let p = parts.get(i);
                    let ry = y1 + rh * i as f64;
                    if st.blocks {
                        c.r(x1, ry + 3.0, x2, ry + rh - 3.0, O { fill: Some(st.surface), ..O::default() });
                    }
                    if let Some(p) = p {
                        if p.on {
                            c.r(x1 + 2.0, ry + 2.0, x2 - 2.0, ry + rh - 2.0, O { r: Some(if st.radius > 0.0 { 4.0 } else { 0.0 }), fill: Some(&sel), stroke: Some("none"), solid: true, ..O::default() });
                        }
                        c.t(x1 + 14.0, ry + rh / 2.0, &p.t, O { bold: p.on, color: if p.on && colored { Some(st.btn_text) } else { None }, ..O::default() });
                    } else {
                        c.greek(x1 + 14.0, ry + rh / 2.0 - 12.0, x2 - 60.0, ry + rh / 2.0 + 12.0, Some(12.0));
                    }
                    if !has("x") {
                        c.chevron(x2 - 16.0, ry + rh / 2.0, Dir::Right, Some(st.mute));
                    }
                    if !st.blocks {
                        c.l(x1, ry + rh, x2, ry + rh, O { stroke: Some(st.mute), sw: Some(1.0), ..O::default() });
                    }
                }
            }
            "card" => {
                let ih = h * 0.55;
                c.r(x1, y1, x2, y2, O { fill: Some(st.surface), r: Some(r.unwrap_or(st.radius * 1.5)), solid: true, ..O::default() });
                c.r(
                    x1,
                    y1,
                    x2,
                    y1 + ih,
                    O { fill: Some(st.strong), r: Some(0.0), stroke: if st.blocks { Some("none") } else { None }, ..O::default() },
                );
                if !st.blocks {
                    c.cross(x1, y1, x2, y1 + ih);
                }
                c.t(x1 + 12.0, y1 + ih + 18.0, if label.is_empty() { "Title" } else { label }, O { bold: true, ..O::default() });
                c.greek(x1 + 12.0, y1 + ih + 32.0, x2 - 12.0, y2 - 8.0, Some(12.0));
            }
            "seg" => {
                let cw = w / (if parts.is_empty() { 1 } else { parts.len() }) as f64;
                c.r(x1, y1, x2, y2, O { r, fill: Some(if st.blocks { base.strong } else { "none" }), ..O::default() });
                for (i, p) in parts.iter().enumerate() {
                    let fi = i as f64;
                    if p.on {
                        c.r(
                            x1 + cw * fi,
                            y1,
                            x1 + cw * (fi + 1.0),
                            y2,
                            O { r, fill: Some(st.accent), stroke: Some(if st.blocks { "none" } else { st.accent }), solid: true, ..O::default() },
                        );
                    } else if i > 0 && !parts[i - 1].on && !st.blocks {
                        c.l(x1 + cw * fi, y1, x1 + cw * fi, y2, O { sw: Some(1.0), ..O::default() });
                    }
                    c.t(
                        x1 + cw * (fi + 0.5),
                        cy,
                        &p.t,
                        O { anchor: Some("middle"), size: Some(13.0), color: Some(if p.on { st.btn_text } else { st.ink }), bold: p.on, ..O::default() },
                    );
                }
            }
            "sel" => {
                c.r(x1, y1, x2, y2, O { r, fill: Some(if st.blocks { st.surface } else { "none" }), ..O::default() });
                c.t(x1 + 12.0, cy, label, O::default());
                c.chevron(x2 - 16.0, cy, Dir::Down, None);
            }
            "chip" => {
                c.r(x1, y1, x2, y2, O { r: Some(h / 2.0), fill: Some(if has("f") || st.blocks { st.strong } else { "none" }), ..O::default() });
                let tc = if colored && (has("f") || st.blocks) { Some(st.btn_text) } else { None };
                c.t(cx, cy, label, O { anchor: Some("middle"), size: Some(12.0), color: tc, ..O::default() });
            }
            "badge" => {
                c.r(x1, y1, x2, y2, O { r: Some(h / 2.0), fill: Some(st.accent), stroke: Some("none"), solid: true, ..O::default() });
                c.t(cx, cy, label, O { anchor: Some("middle"), size: Some(11.0), bold: true, color: Some(st.btn_text), ..O::default() });
            }
            "modal" => {
                let btns: &[Part] = if parts.len() > 2 { &parts[2..] } else { &[] };
                let bh = if btns.is_empty() { 0.0 } else { 46.0 };
                c.r(
                    x1,
                    y1,
                    x2,
                    y2,
                    O { fill: Some(st.surface), r: Some(r.unwrap_or(st.radius * 2.0)), solid: true, stroke: if st.blocks { Some("none") } else { None }, ..O::default() },
                );
                c.t(cx, y1 + 30.0, parts.first().map(|p| p.t.as_str()).unwrap_or(""), O { anchor: Some("middle"), size: Some(17.0), bold: true, ..O::default() });
                match parts.get(1) {
                    Some(p) if !p.t.is_empty() => {
                        c.t(cx, y1 + 58.0, &p.t, O { anchor: Some("middle"), size: Some(13.0), color: Some(st.mute), ..O::default() })
                    }
                    _ => c.greek(x1 + 24.0, y1 + 50.0, x2 - 24.0, y2 - bh - 12.0, None),
                }
                if !btns.is_empty() {
                    c.l(x1, y2 - bh, x2, y2 - bh, O { stroke: Some(st.mute), sw: Some(1.0), ..O::default() });
                    let bw = w / btns.len() as f64;
                    for (i, p) in btns.iter().enumerate() {
                        let fi = i as f64;
                        if i > 0 {
                            c.l(x1 + bw * fi, y2 - bh, x1 + bw * fi, y2, O { stroke: Some(st.mute), sw: Some(1.0), ..O::default() });
                        }
                        // the `*` button gets a neutral fill: weight alone is invisible in the hand fonts
                        if p.on {
                            c.r(x1 + bw * fi + 4.0, y2 - bh + 4.0, x1 + bw * (fi + 1.0) - 4.0, y2 - 4.0, O { r: Some(if st.radius > 0.0 { 4.0 } else { 0.0 }), fill: Some(&sel), stroke: Some("none"), solid: true, ..O::default() });
                        }
                        // coloured, the strong fill is the colour: the text is light
                        let tc = if p.on && colored { st.btn_text } else { st.accent };
                        c.t(x1 + bw * (fi + 0.5), y2 - bh / 2.0, &p.t, O { anchor: Some("middle"), bold: p.on, color: Some(tc), ..O::default() });
                    }
                }
            }
            "sheet" => {
                c.r(
                    x1,
                    y1,
                    x2,
                    y2 + 20.0,
                    O { fill: Some(st.surface), r: Some(r.unwrap_or(16.0)), solid: true, stroke: if st.blocks { Some("none") } else { None }, ..O::default() },
                );
                c.r(cx - 20.0, y1 + 8.0, cx + 20.0, y1 + 13.0, O { r: Some(3.0), fill: Some(st.mute), stroke: Some("none"), solid: true, ..O::default() });
                c.t(cx, y1 + 36.0, label, O { anchor: Some("middle"), size: Some(16.0), bold: true, ..O::default() });
            }
            "toast" => {
                c.r(x1, y1, x2, y2, O { r: Some(h / 2.0), fill: Some(st.ink), stroke: Some("none"), solid: true, ..O::default() });
                c.t(cx, cy, label, O { anchor: Some("middle"), size: Some(13.0), color: Some(if colored { st.btn_text } else { st.bg }), ..O::default() });
            }
            "menu" => {
                c.r(x1, y1, x2, y2, O { fill: Some(st.surface), r: Some(r.unwrap_or(st.radius * 1.5)), solid: true, ..O::default() });
                // a part that is exactly `-` is a divider: no row of its own
                let rows: Vec<&Part> = parts.iter().filter(|p| p.on || p.t != "-").collect();
                let cnt = if parts.is_empty() { it.count.unwrap_or(4.0) as usize } else { rows.len() };
                let rh = if cnt > 0 { h / cnt as f64 } else { 0.0 };
                for i in 0..cnt {
                    let ry = y1 + rh * i as f64;
                    match rows.get(i) {
                        Some(p) => {
                            if p.on {
                                c.r(x1 + 4.0, ry + 2.0, x2 - 4.0, ry + rh - 2.0, O { r: Some(if st.radius > 0.0 { 4.0 } else { 0.0 }), fill: Some(&sel), stroke: Some("none"), solid: true, ..O::default() });
                            }
                            // coloured, the strong fill is the colour: the text is light
                            c.t(x1 + 14.0, ry + rh / 2.0, &p.t, O { bold: p.on, color: if p.on && colored { Some(st.btn_text) } else { None }, ..O::default() })
                        }
                        None => c.greek(x1 + 14.0, ry + rh / 2.0 - 12.0, x2 - 14.0, ry + rh / 2.0 + 12.0, Some(12.0)),
                    }
                }
                let mut seen = 0usize;
                let mut last = 0usize;
                for p in &parts {
                    if p.on || p.t != "-" {
                        seen += 1;
                    } else if seen > 0 && seen < cnt && seen != last {
                        last = seen;
                        let dy = y1 + rh * seen as f64;
                        c.l(x1 + 8.0, dy, x2 - 8.0, dy, O { stroke: Some(st.mute), sw: Some(1.0), ..O::default() });
                    }
                }
            }
            "tip" => {
                let by = f64::max(y1, y2 - 7.0);
                c.r(x1, y1, x2, by, O { r: Some(4.0), fill: Some(st.ink), stroke: Some("none"), solid: true, ..O::default() });
                let tw = f64::min(5.0, (x2 - x1) / 2.0);
                c.poly(&[(cx - tw, by - 0.5), (cx + tw, by - 0.5), (cx, y2)], st.ink);
                c.t(cx, (y1 + by) / 2.0, label, O { anchor: Some("middle"), size: Some(13.0), color: Some(if colored { st.btn_text } else { st.bg }), ..O::default() });
            }
            "table" => {
                let cols = if parts.is_empty() { 3 } else { parts.len() };
                let rows = it.count.unwrap_or(4.0) as usize + 1;
                // the per-cell strokes are thinned out so a big table stays within MAX_LOOP
                let cell_step = ((rows - 1) * cols).div_ceil(MAX_LOOP).max(1);
                let cw = w / cols as f64;
                let rh = h / rows as f64;
                c.r(x1, y1, x2, y2, O { r: Some(0.0), fill: Some(if st.blocks { st.surface } else { "none" }), ..O::default() });
                c.r(x1, y1, x2, y1 + rh, O { r: Some(0.0), fill: Some(st.strong), ..O::default() });
                for i in 1..rows {
                    c.l(x1, y1 + rh * i as f64, x2, y1 + rh * i as f64, O { stroke: Some(st.mute), sw: Some(1.0), ..O::default() });
                }
                for col in 0..cols {
                    let fc = col as f64;
                    if col > 0 && !st.blocks {
                        c.l(x1 + cw * fc, y1, x1 + cw * fc, y2, O { stroke: Some(st.mute), sw: Some(1.0), ..O::default() });
                    }
                    c.t(x1 + cw * fc + 10.0, y1 + rh / 2.0, parts.get(col).map(|p| p.t.as_str()).unwrap_or(""), O { size: Some(12.0), bold: true, color: if colored { Some(st.btn_text) } else { None }, ..O::default() });
                    for i in (1..rows).step_by(cell_step) {
                        let ex = x1 + cw * fc + 10.0 + (cw - 20.0) * (0.4 + c.rng.next_f64() * 0.5);
                        let yy = y1 + rh * (i as f64 + 0.5);
                        c.l(x1 + cw * fc + 10.0, yy, ex, yy, O { stroke: Some(st.mute), sw: Some(if st.blocks { 5.0 } else { 2.0 }), ..O::default() });
                    }
                }
            }
            "side" => {
                // the active row is filled with the strong colour: coloured, its text is light
                let on_row = if colored { st.btn_text } else { st.accent };
                c.r(x1, y1, x2, y2, O { r: Some(0.0), fill: Some(st.surface), solid: true, stroke: Some("none"), ..O::default() });
                c.l(x2, y1, x2, y2, O { sw: Some(1.0), ..O::default() });
                for (i, p) in parts.iter().enumerate() {
                    let ry = y1 + 12.0 + i as f64 * 40.0;
                    if p.on {
                        c.r(x1 + 8.0, ry, x2 - 8.0, ry + 34.0, O { fill: Some(&sel), stroke: Some("none"), solid: true, ..O::default() });
                    }
                    c.r(
                        x1 + 18.0,
                        ry + 9.0,
                        x1 + 34.0,
                        ry + 25.0,
                        O { r: Some(4.0), stroke: Some(if p.on { on_row } else { line_ink }), fill: Some(if st.blocks { st.mute } else { "none" }), ..O::default() },
                    );
                    c.t(x1 + 44.0, ry + 17.0, &p.t, O { size: Some(13.0), bold: p.on, color: Some(if p.on { on_row } else { st.ink }), ..O::default() });
                }
            }
            "ico" => {
                let name = label.trim().to_lowercase();
                let prims = if name.is_empty() { None } else { icons::glyph(&name) };
                if !name.is_empty() && prims.is_none() {
                    let help = did_you_mean(&name, icons::NAMES.iter().copied());
                    warn_d(&mut warnings, &at, format!("unknown icon \"{}\"; known: {}", shorten(label.trim()), icons::NAMES.join(", ")), label.trim(), "not a known icon", help);
                }
                if let Some(prims) = prims {
                    c.icon(&prims, x1, y1, w, h, st.ink);
                } else {
                    c.r(x1, y1, x2, y2, O { r: Some(f64::min(w, h) * 0.22), fill: Some(if st.blocks { if colored { st.ink } else { st.mute } } else { "none" }), ..O::default() });
                    if !st.blocks {
                        c.e(cx, cy, w * 0.2, h * 0.2, O::default());
                    }
                }
            }
            "chart" => {
                let cnt = it.count.unwrap_or(6.0) as i64;
                let bw = (w - 16.0) / cnt.max(1) as f64;
                // coloured: the highlighted bar has the colour, the others a 40 % tint of it
                let tint = if colored { blend(st.strong, base.bg, 0.4) } else { st.strong.to_string() };
                for i in 0..cnt {
                    let fi = i as f64;
                    let bh = (h - 12.0) * (0.25 + c.rng.next_f64() * 0.7);
                    let hi = i == cnt - 2;
                    c.r(
                        x1 + 12.0 + bw * fi,
                        y2 - bh,
                        x1 + 8.0 + bw * (fi + 1.0) - 4.0,
                        y2,
                        O { r: Some(0.0), fill: Some(if hi { st.accent } else { &tint }), solid: hi, ..O::default() },
                    );
                }
                c.l(x1, y1, x1, y2, O::default());
                c.l(x1, y2, x2, y2, O::default());
            }
            "kbd" => {
                c.r(x1, y1, x2, y2, O { r: Some(0.0), fill: Some(st.strong), stroke: Some("none"), solid: true, ..O::default() });
                c.l(x1, y1, x2, y1, O { sw: Some(1.0), ..O::default() });
                let rows = [10.0, 9.0, 7.0, 3.0];
                let kh = (h - 30.0) / 4.0;
                for (ri, &cnt) in rows.iter().enumerate() {
                    let last = ri == 3;
                    let span = if last { w - 12.0 } else { (w - 12.0) * (cnt / 10.0) };
                    let kw = span / cnt;
                    let ox = x1 + 6.0 + (w - 12.0 - span) / 2.0;
                    for k in 0..cnt as usize {
                        let wide = last && k == 1;
                        let kx = if last { ox + [0.0, span * 0.22, span * 0.78][k] } else { ox + kw * k as f64 };
                        let kwid = if last {
                            if wide {
                                span * 0.56
                            } else {
                                span * 0.22
                            }
                        } else {
                            kw
                        };
                        let fr = ri as f64;
                        c.r(
                            kx + 3.0,
                            y1 + 8.0 + kh * fr + 3.0,
                            kx + kwid - 3.0,
                            y1 + 8.0 + kh * (fr + 1.0) - 3.0,
                            O { r: Some(5.0), fill: Some(st.surface), sw: Some(1.0), solid: true, ..O::default() },
                        );
                    }
                }
            }
            "nav" => {
                c.r(x1, y1, x2, y2, O { r: Some(0.0), fill: Some(st.surface), stroke: Some("none"), solid: true, ..O::default() });
                c.l(x1, y2, x2, y2, O { sw: Some(1.0), ..O::default() });
                c.t(cx, cy, parts.first().map(|p| p.t.as_str()).unwrap_or(""), O { anchor: Some("middle"), size: Some(16.0), bold: true, ..O::default() });
                if let Some(p) = parts.get(1).filter(|p| !p.t.is_empty()) {
                    c.chevron(x1 + 16.0, cy, Dir::Left, Some(st.accent));
                    c.t(x1 + 26.0, cy, &p.t, O { color: Some(st.accent), ..O::default() });
                }
                if let Some(p) = parts.get(2).filter(|p| !p.t.is_empty()) {
                    c.t(x2 - 16.0, cy, &p.t, O { anchor: Some("end"), color: Some(st.accent), ..O::default() });
                }
            }
            "tabs" => {
                let cw = w / (if parts.is_empty() { 1 } else { parts.len() }) as f64;
                c.r(x1, y1, x2, y2, O { r: Some(0.0), fill: Some(st.surface), stroke: Some("none"), solid: true, ..O::default() });
                c.l(x1, y1, x2, y1, O { sw: Some(1.0), ..O::default() });
                for (i, p) in parts.iter().enumerate() {
                    let tx = x1 + cw * (i as f64 + 0.5);
                    let col = if p.on {
                        st.accent
                    } else if st.blocks {
                        st.mute
                    } else {
                        st.ink
                    };
                    let fill = if st.blocks {
                        col
                    } else if p.on {
                        st.ink
                    } else {
                        "none"
                    };
                    c.r(tx - 11.0, y1 + 12.0, tx + 11.0, y1 + 34.0, O { r: Some(6.0), stroke: Some(if st.blocks { "none" } else { col }), fill: Some(fill), solid: p.on, ..O::default() });
                    c.t(tx, y1 + 48.0, &p.t, O { anchor: Some("middle"), size: Some(10.5), color: Some(col), bold: p.on, ..O::default() });
                }
            }
            "status" => {
                c.t(x1 + 24.0, cy, if label.is_empty() { "9:41" } else { label }, O { size: Some(13.0), bold: true, ..O::default() });
                c.r(x2 - 46.0, cy - 6.0, x2 - 22.0, cy + 6.0, O { r: Some(3.0), sw: Some(1.0), stroke: Some(line_ink), ..O::default() });
                c.r(x2 - 44.0, cy - 4.0, x2 - 30.0, cy + 4.0, O { r: Some(1.5), fill: Some(line_ink), stroke: Some("none"), solid: true, ..O::default() });
                for i in 0..4 {
                    let fi = i as f64;
                    c.r(
                        x2 - 76.0 + fi * 5.0,
                        cy + 5.0 - (fi + 1.0) * 2.6,
                        x2 - 73.0 + fi * 5.0,
                        cy + 5.0,
                        O { r: Some(0.5), fill: Some(line_ink), stroke: Some("none"), solid: true, ..O::default() },
                    );
                }
            }
            _ => {}
        }
        if st.dims && it.nums.len() == 4 && !line {
            dims_out.push(format!(
                "<text x=\"{}\" y=\"{}\" font-size=\"8.5\" font-family=\"{}\" fill=\"{}\">{},{} {}×{}</text>",
                f(x1 + 3.0),
                f(y1 + 10.0),
                MONO,
                base.marks,
                n(js_round(x1)),
                n(js_round(y1)),
                n(js_round(w)),
                n(js_round(h))
            ));
        }
    }

    if capped {
        warn_d(
            &mut warnings,
            &At::NONE,
            format!("output: SVG is over {} bytes, the items after that are skipped", svg_cap),
            "",
            "",
            Some("use fewer items or a simpler style".to_string()),
        );
    }

    // assemble
    let cw = w_ + pad * 2.0;
    let ch = h_ + pad * 2.0;
    let mut bg_grid = String::new();
    if let Some(g) = st.grid {
        let id = format!("g-{}", uid);
        if g.dots {
            defs.push(format!(
                "<pattern id=\"{}\" width=\"{}\" height=\"{}\" patternUnits=\"userSpaceOnUse\"><circle cx=\"1\" cy=\"1\" r=\"1\" fill=\"{}\"/></pattern>",
                id,
                n(g.step),
                n(g.step),
                g.color
            ));
        } else {
            defs.push(format!(
                "<pattern id=\"{}\" width=\"{}\" height=\"{}\" patternUnits=\"userSpaceOnUse\"><path d=\"M{} 0H0V{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1\"/></pattern>",
                id,
                n(g.step),
                n(g.step),
                n(g.step),
                n(g.step),
                g.color
            ));
        }
        bg_grid = format!("<rect width=\"{}\" height=\"{}\" fill=\"url(#{})\"/>", n(cw), n(ch), id);
    }
    defs.push(format!(
        "<clipPath id=\"c-{}\"><rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"{}\"/></clipPath>",
        uid,
        n(w_),
        n(h_),
        n(st.radius * 2.0)
    ));
    let mut rulers = String::new();
    if st.dims {
        // tick counts come from the clamped canvas size, at most MAX_LOOP
        for i in 0..=((w_ / 50.0).floor() as usize).min(MAX_LOOP) {
            let x = i as f64 * 50.0;
            let major = i % 2 == 0;
            rulers += &format!("<path d=\"M{} -4V{}\" stroke=\"{}\" stroke-width=\"1\"/>", n(x), if major { -12 } else { -8 }, st.marks);
            if major {
                rulers += &format!(
                    "<text x=\"{}\" y=\"-16\" font-size=\"9\" text-anchor=\"middle\" fill=\"{}\" font-family=\"{}\">{}</text>",
                    n(x),
                    st.marks,
                    MONO,
                    n(x)
                );
            }
        }
        for i in 0..=((h_ / 50.0).floor() as usize).min(MAX_LOOP) {
            let y = i as f64 * 50.0;
            let major = i % 2 == 0;
            rulers += &format!("<path d=\"M-4 {}H{}\" stroke=\"{}\" stroke-width=\"1\"/>", n(y), if major { -12 } else { -8 }, st.marks);
            if major {
                rulers += &format!(
                    "<text x=\"-15\" y=\"{}\" font-size=\"9\" text-anchor=\"end\" fill=\"{}\" font-family=\"{}\">{}</text>",
                    n(y + 3.0),
                    st.marks,
                    MONO,
                    n(y)
                );
            }
        }
    }
    let frame = if st.blocks {
        String::new()
    } else {
        format!(
            "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/>",
            n(w_),
            n(h_),
            n(st.radius * 2.0),
            st.ink,
            n(f64::max(1.0, st.sw))
        )
    };
    let inner = format!(
        "<rect width=\"{}\" height=\"{}\" fill=\"{}\"/>{}<g transform=\"translate({} {})\" font-family=\"{}\" font-weight=\"{}\"><g clip-path=\"url(#c-{})\">{}</g>{}{}{}</g>",
        n(cw),
        n(ch),
        st.bg,
        bg_grid,
        n(pad),
        n(pad),
        st.font,
        st.weight,
        uid,
        c.out.join(""),
        frame,
        dims_out.join(""),
        rulers
    );
    let scale = match opts.scale {
        Some(s) => limits::clamp_scale(s, &fmt_num(s), &At::NONE, &mut warnings),
        None => 1.0,
    };
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\"><defs>{}</defs>{}</svg>",
        f(cw * scale),
        f(ch * scale),
        n(cw),
        n(ch),
        defs.join(""),
        inner
    );
    Rendered { svg, width: cw, height: ch, warnings, style: name.to_string() }
}

/// Every style side by side in one image.
pub fn sheet(src: &str, opts: &SheetOpts) -> Rendered {
    sheet_doc(&parse(src), opts)
}

/// [`sheet`] for a document that is already parsed.
pub fn sheet_doc(doc: &Doc, opts: &SheetOpts) -> Rendered {
    let mut list_warnings: Vec<Warning> = Vec::new();
    let mut names: Vec<String> = match &opts.styles {
        Some(v) => v
            .iter()
            .map(|s| s.trim())
            .filter(|s| {
                let ok = has_style(s);
                if !ok {
                    warn_d(&mut list_warnings, &At::NONE, format!("unknown style \"{}\"; valid: {}", shorten(s), style_names().join(", ")), "", "", style_help(s));
                }
                ok
            })
            .map(String::from)
            .collect(),
        None => style_names().into_iter().map(String::from).collect(),
    };
    if names.len() > MAX_SHEET_TILES {
        warn_d(&mut list_warnings, &At::NONE, format!("styles: you entered {}, using {}", names.len(), MAX_SHEET_TILES), "", "", Some(format!("the allowed size is {} styles", MAX_SHEET_TILES)));
        names.truncate(MAX_SHEET_TILES);
    }
    if names.is_empty() {
        // nothing valid was asked for: the default style, as a single image
        let mut r = render_doc(doc, &Opts { seed: opts.seed, scale: opts.scale, ..Opts::default() });
        list_warnings.append(&mut r.warnings);
        r.warnings = list_warnings;
        return r;
    }
    let cols = match opts.cols {
        Some(c) if c > 0 => c,
        _ => names.len().min(if names.len() > 10 { 6 } else { 5 }).max(1),
    };
    let gap = 16.0;
    let cap = 30.0;
    let tiles: Vec<Rendered> = names
        .iter()
        .enumerate()
        .map(|(i, nm)| {
            render_doc(doc,&Opts { style: Some(nm.clone()), seed: opts.seed, id: Some(format!("{}{}", nm, i)), ..Opts::default() })
        })
        .collect();
    let tw = tiles.iter().map(|t| t.width).fold(0.0, f64::max);
    let th = tiles.iter().map(|t| t.height).fold(0.0, f64::max);
    let rows = names.len().div_ceil(cols);
    let w = cols as f64 * (tw + gap) + gap;
    let h = rows as f64 * (th + cap + gap) + gap;
    let mut body = format!("<rect width=\"{}\" height=\"{}\" fill=\"#e7e9ee\"/>", n(w), n(h));
    for (i, t) in tiles.iter().enumerate() {
        let x = gap + (i % cols) as f64 * (tw + gap);
        let y = gap + (i / cols) as f64 * (th + cap + gap);
        body += &format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"{}\" font-size=\"17\" font-weight=\"700\" fill=\"#1f2937\">{}. {}</text>",
            n(x + 2.0),
            n(y + 20.0),
            SANS,
            i + 1,
            names[i]
        );
        body += &t.svg.replacen("<svg ", &format!("<svg x=\"{}\" y=\"{}\" ", n(x), n(y + cap)), 1);
    }
    let scale = match opts.scale {
        Some(s) if s.is_finite() => s.clamp(limits::SCALE_MIN, limits::SCALE_MAX),
        _ => 1.0,
    };
    Rendered {
        svg: format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">{}</svg>",
            n(w * scale),
            n(h * scale),
            n(w),
            n(h),
            body
        ),
        width: w,
        height: h,
        warnings: {
            list_warnings.extend(tiles.first().map(|t| t.warnings.clone()).unwrap_or_default());
            list_warnings
        },
        style: "sheet".to_string(),
    }
}

/// The CLI logic: `all` or a comma list renders a sheet, anything else one style.
pub fn render_auto(src: &str, style_arg: Option<&str>, seed: Option<f64>, scale: Option<f64>) -> Rendered {
    render_auto_doc(&parse(src), style_arg, seed, scale)
}

/// [`render_auto`] with files for `use`; `name` is the id of the top file.
pub fn render_auto_with(
    src: &str,
    name: Option<&str>,
    res: &dyn Resolve,
    style_arg: Option<&str>,
    seed: Option<f64>,
    scale: Option<f64>,
) -> Rendered {
    render_auto_doc(&parse_with(src, name, res), style_arg, seed, scale)
}

/// Like [`render_auto_with`] for a document that is already parsed.
pub fn render_auto_doc(doc: &Doc, style_arg: Option<&str>, seed: Option<f64>, scale: Option<f64>) -> Rendered {
    match style_arg {
        Some("all") => sheet_doc(doc, &SheetOpts { seed, scale, ..SheetOpts::default() }),
        Some(s) if s.contains(',') => sheet_doc(
            doc,
            &SheetOpts { seed, scale, styles: Some(s.split(',').map(String::from).collect()), ..SheetOpts::default() },
        ),
        _ => render_doc(doc, &Opts { style: style_arg.map(String::from), seed, scale, ..Opts::default() }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_cap_skips_the_rest_with_one_warning() {
        let doc = parse("t 1 1 a; t 2 2 b; t 3 3 c; t 4 4 d");
        let r = render_inner(&doc, &Opts::default(), 150);
        assert!(r.svg.contains(">a<"));
        assert!(!r.svg.contains(">d<"));
        let caps: Vec<_> = r.warnings.iter().filter(|w| w.msg.starts_with("output: SVG is over")).collect();
        assert_eq!(caps.len(), 1);
    }

    #[test]
    fn unescape_six_escapes_only() {
        assert_eq!(unescape(r#"\# \" \; \| \* \\ C:\temp"#), r#"# " ; | * \ C:\temp"#);
    }

    #[test]
    fn parts_split_on_unescaped_pipe_only() {
        let (p, dropped) = parts_of(r"a\|b|*c|\*d");
        assert!(!dropped);
        let v: Vec<(bool, &str)> = p.iter().map(|x| (x.on, x.t.as_str())).collect();
        assert_eq!(v, vec![(false, "a|b"), (true, "c"), (false, "*d")]);
        let many = vec!["x"; 101].join("|");
        let (p, dropped) = parts_of(&many);
        assert_eq!(p.len(), 100);
        assert!(dropped);
    }

    #[test]
    fn every_icon_name_draws_a_glyph_without_the_frame() {
        for name in icons::NAMES {
            let r = render(&format!("s 60 60; ico 10 10 50 50 {}", name.to_uppercase()), &Opts::default());
            assert!(r.warnings.is_empty(), "{}: {:?}", name, r.warnings.iter().map(|w| &w.msg).collect::<Vec<_>>());
            assert!(!r.svg.contains("<rect x=\"10\" y=\"10\""), "{} keeps the frame", name);
            assert!(r.svg.contains("<path") || r.svg.contains("<ellipse"), "{} draws nothing", name);
        }
    }

    #[test]
    fn unknown_icon_keeps_the_old_shape_and_warns() {
        let r = render("s 60 60; ico 10 10 50 50 Rocket", &Opts::default());
        let w: Vec<_> = r.warnings.iter().map(|w| w.msg.as_str()).collect();
        assert_eq!(w.len(), 1);
        assert!(w[0].starts_with("unknown icon \"Rocket\"; known: gear, home, user,"), "{}", w[0]);
        assert!(r.svg.contains("<rect x=\"10\" y=\"10\""));
        let plain = render("s 60 60; ico 10 10 50 50", &Opts::default());
        assert!(plain.warnings.is_empty());
    }
}
