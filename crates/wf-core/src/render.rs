//! Renderer. Port of `render` and `sheet` from explore/wf.js, line by line.
//! Order of PRNG calls matters: it must match the JS evaluation order.

use crate::parser::{parse, Doc, Item, POINT};
use crate::style::{lookup, style_names, Style, MONO, SANS};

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
    pub warnings: Vec<String>,
    pub style: String,
}

// ---- number helpers -------------------------------------------------------

/// JS number to string for the values we print (no exponent forms, `-0` is `0`).
fn n(v: f64) -> String {
    if v == 0.0 {
        "0".to_string()
    } else {
        format!("{}", v)
    }
}

/// JS `Math.round`: round half up.
fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// JS `Math.round(v * 10) / 10`.
pub fn f1(v: f64) -> f64 {
    js_round(v * 10.0) / 10.0
}

/// `${f1(v)}`
fn f(v: f64) -> String {
    n(f1(v))
}

/// JS `a || b` for numbers.
fn or_num(a: Option<f64>, b: f64) -> f64 {
    match a {
        Some(v) if v != 0.0 && !v.is_nan() => v,
        _ => b,
    }
}

/// JS `String.length` (UTF-16 units).
fn jslen(s: &str) -> f64 {
    s.encode_utf16().count() as f64
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// JS ToInt32 as u32 bits.
fn to_u32(v: f64) -> u32 {
    if !v.is_finite() {
        0
    } else {
        v.trunc().rem_euclid(4294967296.0) as u32
    }
}

// ---- PRNG ----------------------------------------------------------------

/// mulberry32, exactly as the prototype.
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

struct Part {
    on: bool,
    t: String,
}

fn parts_of(label: &str) -> Vec<Part> {
    if label.is_empty() {
        return vec![];
    }
    label
        .split('|')
        .map(|p| p.trim())
        .map(|p| Part { on: p.starts_with('*'), t: p.strip_prefix('*').unwrap_or(p).to_string() })
        .collect()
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
        (self.rng.next_f64() - 0.5) * 2.0 * a * self.st.rough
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
                    while k < w + h {
                        let (ax, ay) = if k <= w { (x1 + k, y1) } else { (x2, y1 + k - w) };
                        let (bx, by) = if k <= h { (x1, y1 + k) } else { (x1 + k - h, y2) };
                        d += &self.seg(ax, ay, bx, by);
                        k += 6.0;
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
        let size = or_num(o.size, 14.0) * st.fs;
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
        let gap = or_num(gap, f64::max(9.0, 13.0 * st.fs));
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
    let requested = opts.style.as_deref().or(doc.style.as_deref()).unwrap_or("clean");
    let (name, st) = lookup(requested);
    let w_ = doc.w;
    let h_ = doc.h;
    let pad = opts.pad.unwrap_or(if st.dims { 38.0 } else { 20.0 });
    let uid = opts.id.clone().unwrap_or_else(|| name.to_string());
    let seed = or_num(opts.seed, 7.0);
    let mut warnings = doc.warnings.clone();
    let mut c = Ctx {
        st,
        rng: Mulberry::new(to_u32(seed)),
        out: Vec::new(),
        line_ink: if st.blocks { st.mute } else { st.ink },
        shape_ink: if st.blocks { "none" } else { st.ink },
    };
    let mut defs: Vec<String> = Vec::new();
    let mut dims_out: Vec<String> = Vec::new();
    let line_ink = c.line_ink;

    let sx = if doc.gx != 0.0 { w_ / doc.gx } else { 1.0 };
    let sy = if doc.gy != 0.0 { h_ / doc.gy } else { 1.0 };
    let mut top = 0.0;
    let mut bot = h_;

    let mut items: Vec<&Item> = doc.items.iter().collect();
    items.sort_by(|a, b| a.z.partial_cmp(&b.z).unwrap_or(std::cmp::Ordering::Equal).then(a.n.cmp(&b.n)));

    for it in items {
        let parts = parts_of(&it.label);
        let has = |fl: &str| it.has(fl);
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
                n(it.nums.first().copied().unwrap_or(4.0))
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
            continue;
        }
        if POINT.contains(&it.op.as_str()) {
            let x = it.nums[0] * sx;
            let y = it.nums[1] * sy;
            let size = or_num(it.num, if it.op == "h" { 24.0 } else if it.op == "n" { 12.0 } else { 15.0 });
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
                &it.label,
                O { size: Some(size), anchor: Some(anchor), bold: has("b") || it.op == "h", color: Some(color), ..O::default() },
            );
            continue;
        }
        let boxed: Option<[f64; 4]> = if it.nums.len() == 4 {
            Some([it.nums[0] * sx, it.nums[1] * sy, it.nums[2] * sx, it.nums[3] * sy])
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
                    let w = f64::min(w_ - 48.0, 340.0);
                    let h = 190.0;
                    Some([(w_ - w) / 2.0, (h_ - h) / 2.0, (w_ + w) / 2.0, (h_ + h) / 2.0])
                }
                "toast" => {
                    let w = f64::min(w_ - 64.0, 320.0);
                    Some([(w_ - w) / 2.0, bot - 60.0, (w_ + w) / 2.0, bot - 16.0])
                }
                _ => None,
            }
        };
        let Some([mut x1, mut y1, mut x2, mut y2]) = boxed else {
            warnings.push(format!("\"{} {}\": needs x1 y1 x2 y2", it.op, it.label));
            continue;
        };
        let line = it.op == "l" || it.op == "a";
        if !line {
            if x1 > x2 {
                std::mem::swap(&mut x1, &mut x2);
            }
            if y1 > y2 {
                std::mem::swap(&mut y1, &mut y2);
            }
        }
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
        let label = it.label.as_str();
        let on_star = label.starts_with('*');
        let nolabel_star = label.strip_prefix('*').unwrap_or(label);
        let mid = O { anchor: Some("middle"), ..O::default() };
        match it.op.as_str() {
            "b" => {
                c.r(x1, y1, x2, y2, O { fill: Some(fill_of), dash, r, solid: has("o"), ..O::default() });
                c.t(cx, cy, label, mid);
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
                c.t(cx, cy, label, O { anchor: Some("middle"), size: Some(f64::min(14.0, h * 0.4)), bold: true, ..O::default() });
            }
            "p" => c.greek(x1, y1, x2, y2, None),
            "l" => c.l(x1, y1, x2, y2, O { dash, ..O::default() }),
            "a" => {
                let stroke = if has("n") { Some(st.accent) } else { None };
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
                    c.t(cx, cy, label, O { anchor: Some("middle"), bold: true, color: Some(st.accent), ..O::default() });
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
                c.e(x1 + h / 2.0 + 2.0, cy - 1.0, 5.0, 5.0, O { stroke: Some(line_ink), ..O::default() });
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
                        O { r: Some(3.0), fill: Some(if st.blocks && on { st.accent } else { "none" }), stroke: Some(line_ink), ..O::default() },
                    );
                    if on {
                        let o = O { stroke: Some(st.accent), sw: Some(f64::max(2.0, st.sw)), ..O::default() };
                        c.l(x1 + s * 0.22, cy, x1 + s * 0.42, cy + s * 0.22, o);
                        c.l(x1 + s * 0.42, cy + s * 0.22, x1 + s * 0.8, cy - s * 0.25, o);
                    }
                } else {
                    c.e(x1 + s / 2.0, cy, s / 2.0, s / 2.0, O { stroke: Some(line_ink), ..O::default() });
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
                        fill: Some(if on { st.accent } else { st.strong }),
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
                let px = x1 + (w * it.num.unwrap_or(50.0)) / 100.0;
                c.l(x1, cy, x2, cy, O { stroke: Some(st.mute), sw: Some(3.0), ..O::default() });
                c.l(x1, cy, px, cy, O { stroke: Some(st.accent), sw: Some(3.0), ..O::default() });
                c.e(px, cy, 8.0, 8.0, O { fill: Some(st.surface), stroke: Some(line_ink), ..O::default() });
            }
            "prog" => {
                let px = x1 + (w * it.num.unwrap_or(50.0)) / 100.0;
                c.r(x1, y1, x2, y2, O { r: Some(h / 2.0), fill: Some(st.strong), stroke: Some("none"), solid: true, ..O::default() });
                c.r(x1, y1, px, y2, O { r: Some(h / 2.0), fill: Some(st.accent), stroke: Some("none"), solid: true, ..O::default() });
            }
            "list" => {
                let cnt = if parts.is_empty() { or_num(it.num, 4.0) as usize } else { parts.len() };
                let rh = h / cnt as f64;
                for i in 0..cnt {
                    let p = parts.get(i);
                    let ry = y1 + rh * i as f64;
                    if st.blocks {
                        c.r(x1, ry + 3.0, x2, ry + rh - 3.0, O { fill: Some(st.surface), ..O::default() });
                    }
                    if let Some(p) = p {
                        c.t(x1 + 14.0, ry + rh / 2.0, &p.t, O { bold: p.on, ..O::default() });
                    } else {
                        c.greek(x1 + 14.0, ry + rh / 2.0 - 12.0, x2 - 60.0, ry + rh / 2.0 + 12.0, Some(12.0));
                    }
                    c.chevron(x2 - 16.0, ry + rh / 2.0, Dir::Right, Some(st.mute));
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
                c.r(x1, y1, x2, y2, O { r, fill: Some(if st.blocks { st.strong } else { "none" }), ..O::default() });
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
                c.t(cx, cy, label, O { anchor: Some("middle"), size: Some(12.0), ..O::default() });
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
                        c.t(x1 + bw * (fi + 0.5), y2 - bh / 2.0, &p.t, O { anchor: Some("middle"), bold: p.on, color: Some(st.accent), ..O::default() });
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
                c.t(cx, cy, label, O { anchor: Some("middle"), size: Some(13.0), color: Some(st.bg), ..O::default() });
            }
            "table" => {
                let cols = if parts.is_empty() { 3 } else { parts.len() };
                let rows = or_num(it.num, 4.0) as usize + 1;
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
                    c.t(x1 + cw * fc + 10.0, y1 + rh / 2.0, parts.get(col).map(|p| p.t.as_str()).unwrap_or(""), O { size: Some(12.0), bold: true, ..O::default() });
                    for i in 1..rows {
                        let ex = x1 + cw * fc + 10.0 + (cw - 20.0) * (0.4 + c.rng.next_f64() * 0.5);
                        let yy = y1 + rh * (i as f64 + 0.5);
                        c.l(x1 + cw * fc + 10.0, yy, ex, yy, O { stroke: Some(st.mute), sw: Some(if st.blocks { 5.0 } else { 2.0 }), ..O::default() });
                    }
                }
            }
            "side" => {
                c.r(x1, y1, x2, y2, O { r: Some(0.0), fill: Some(st.surface), solid: true, stroke: Some("none"), ..O::default() });
                c.l(x2, y1, x2, y2, O { sw: Some(1.0), ..O::default() });
                for (i, p) in parts.iter().enumerate() {
                    let ry = y1 + 12.0 + i as f64 * 40.0;
                    if p.on {
                        c.r(x1 + 8.0, ry, x2 - 8.0, ry + 34.0, O { fill: Some(st.strong), stroke: Some("none"), solid: true, ..O::default() });
                    }
                    c.r(
                        x1 + 18.0,
                        ry + 9.0,
                        x1 + 34.0,
                        ry + 25.0,
                        O { r: Some(4.0), stroke: Some(if p.on { st.accent } else { line_ink }), fill: Some(if st.blocks { st.mute } else { "none" }), ..O::default() },
                    );
                    c.t(x1 + 44.0, ry + 17.0, &p.t, O { size: Some(13.0), bold: p.on, color: Some(if p.on { st.accent } else { st.ink }), ..O::default() });
                }
            }
            "ico" => {
                c.r(x1, y1, x2, y2, O { r: Some(f64::min(w, h) * 0.22), fill: Some(if st.blocks { st.mute } else { "none" }), ..O::default() });
                if !st.blocks {
                    c.e(cx, cy, w * 0.2, h * 0.2, O::default());
                }
            }
            "chart" => {
                let cnt = or_num(it.num, 6.0) as i64;
                let bw = (w - 16.0) / cnt as f64;
                for i in 0..cnt {
                    let fi = i as f64;
                    let bh = (h - 12.0) * (0.25 + c.rng.next_f64() * 0.7);
                    let hi = i == cnt - 2;
                    c.r(
                        x1 + 12.0 + bw * fi,
                        y2 - bh,
                        x1 + 8.0 + bw * (fi + 1.0) - 4.0,
                        y2,
                        O { r: Some(0.0), fill: Some(if hi { st.accent } else { st.strong }), solid: hi, ..O::default() },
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
                    } else if p.on && st.rough == 0.0 {
                        st.strong
                    } else {
                        "none"
                    };
                    c.r(tx - 11.0, y1 + 12.0, tx + 11.0, y1 + 34.0, O { r: Some(6.0), stroke: Some(if st.blocks { "none" } else { col }), fill: Some(fill), ..O::default() });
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
                st.accent,
                n(js_round(x1)),
                n(js_round(y1)),
                n(js_round(w)),
                n(js_round(h))
            ));
        }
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
        let mut x = 0.0;
        while x <= w_ {
            let major = x % 100.0 == 0.0;
            rulers += &format!("<path d=\"M{} -4V{}\" stroke=\"{}\" stroke-width=\"1\"/>", n(x), if major { -12 } else { -8 }, st.accent);
            if major {
                rulers += &format!(
                    "<text x=\"{}\" y=\"-16\" font-size=\"9\" text-anchor=\"middle\" fill=\"{}\" font-family=\"{}\">{}</text>",
                    n(x),
                    st.accent,
                    MONO,
                    n(x)
                );
            }
            x += 50.0;
        }
        let mut y = 0.0;
        while y <= h_ {
            let major = y % 100.0 == 0.0;
            rulers += &format!("<path d=\"M-4 {}H{}\" stroke=\"{}\" stroke-width=\"1\"/>", n(y), if major { -12 } else { -8 }, st.accent);
            if major {
                rulers += &format!(
                    "<text x=\"-15\" y=\"{}\" font-size=\"9\" text-anchor=\"end\" fill=\"{}\" font-family=\"{}\">{}</text>",
                    n(y + 3.0),
                    st.accent,
                    MONO,
                    n(y)
                );
            }
            y += 50.0;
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
    let scale = or_num(opts.scale, 1.0);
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
    let names: Vec<String> = match &opts.styles {
        Some(v) => v.clone(),
        None => style_names().into_iter().map(String::from).collect(),
    };
    let cols = match opts.cols {
        Some(c) if c > 0 => c,
        _ => names.len().min(if names.len() > 10 { 6 } else { 5 }).max(1),
    };
    let gap = 16.0;
    let cap = 30.0;
    let doc = parse(src);
    let tiles: Vec<Rendered> = names
        .iter()
        .enumerate()
        .map(|(i, nm)| {
            render_doc(&doc, &Opts { style: Some(nm.clone()), seed: opts.seed, id: Some(format!("{}{}", nm, i)), ..Opts::default() })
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
    let scale = or_num(opts.scale, 1.0);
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
        warnings: tiles.first().map(|t| t.warnings.clone()).unwrap_or_default(),
        style: "sheet".to_string(),
    }
}

/// The CLI logic: `all` or a comma list renders a sheet, anything else one style.
pub fn render_auto(src: &str, style_arg: Option<&str>, seed: Option<f64>, scale: Option<f64>) -> Rendered {
    match style_arg {
        Some("all") => sheet(src, &SheetOpts { seed, scale, ..SheetOpts::default() }),
        Some(s) if s.contains(',') => sheet(
            src,
            &SheetOpts { seed, scale, styles: Some(s.split(',').map(String::from).collect()), ..SheetOpts::default() },
        ),
        _ => render(src, &Opts { style: style_arg.map(String::from), seed, scale, ..Opts::default() }),
    }
}
