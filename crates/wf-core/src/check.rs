//! Check mode: lays a document out and reports what is wrong with it, as text
//! or JSON, so nobody has to look at the image to find out.

use crate::layout::{layout_with, resolve, text_width, Entry, Measure};
use crate::diagnostic::{diagnostics, finding_diagnostics, Diagnostic};
use crate::parser::{Doc, Warning};
use crate::render::{parts_of, render_doc, unescape, Opts};

/// Most findings listed; the rest are counted in one warning.
pub const MAX_FINDINGS: usize = 2000;
/// Most overlapping pairs looked at before the scan stops (with a warning).
pub const MAX_PAIRS: usize = 4 * MAX_FINDINGS;

const EPS: f64 = 1e-6;
/// Text may be this much wider than its space before it is reported (px).
const SLACK: f64 = 1.0;

/// Finds the characters of a text that a font cannot draw: `(text, font family list, bold)`
/// gives the family actually used (for the message) and the characters, distinct and in order.
pub type Glyphs<'a> = &'a dyn Fn(&str, &str, bool) -> (String, Vec<char>);

/// What a finding is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Overlap,
    Outside,
    TextOverflow,
    Hidden,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Overlap => "overlap",
            Kind::Outside => "outside",
            Kind::TextOverflow => "text-overflow",
            Kind::Hidden => "hidden",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub kind: Kind,
    /// The included file (`use`) the statement is in; `None` = the top file.
    pub file: Option<String>,
    pub line: usize,
    pub stmt: String,
    pub msg: String,
    /// The other statement involved (`overlap`, `hidden`).
    pub other_line: Option<usize>,
    /// The included file of the other statement; `None` = the top file.
    pub other_file: Option<String>,
    /// The command word of the other statement (`overlap`, `hidden`).
    pub other_op: Option<String>,
    /// Place of the statement in the expanded document (0 = unknown), see `Doc::order`.
    pub seq: usize,
}

/// One placed item, as listed by `--items` and in the JSON.
#[derive(Clone, Debug, PartialEq)]
pub struct ReportItem {
    pub file: Option<String>,
    pub line: usize,
    pub op: String,
    pub label: String,
    pub rect: [f64; 4],
    pub z: f64,
    pub docked: bool,
    pub overlay: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub overlap: usize,
    pub outside: usize,
    pub text_overflow: usize,
    pub hidden: usize,
    pub warnings: usize,
    pub items: usize,
}

impl Summary {
    pub fn findings(&self) -> usize {
        self.overlap + self.outside + self.text_overflow + self.hidden
    }
}

#[derive(Clone, Debug)]
pub struct Report {
    pub style: String,
    pub w: f64,
    pub h: f64,
    /// `glyphs` (real font advances) or `estimate` (per-em factor).
    pub width_method: &'static str,
    pub warnings: Vec<Warning>,
    pub items: Vec<ReportItem>,
    pub findings: Vec<Finding>,
    pub summary: Summary,
    /// The source texts of the document (see `Doc::sources`), for diagnostics.
    pub sources: Vec<(Option<String>, String)>,
    /// `(file, line)` of every statement in expanded order (see `Doc::order`), for diagnostics.
    pub order: Vec<(Option<String>, usize)>,
    /// The name of the top file shown in diagnostics (`None` = `<input>`).
    pub name: Option<String>,
}

fn cut(s: &str, max: usize) -> String {
    if s.chars().count() > max {
        let head: String = s.chars().take(max.saturating_sub(3)).collect();
        format!("{}...", head)
    } else {
        s.to_string()
    }
}

/// `btn "Save"`: the command and its label (cut to 24 characters).
fn desc(e: &Entry) -> String {
    if e.label.is_empty() {
        e.op.clone()
    } else {
        format!("{} \"{}\"", e.op, cut(&e.label, 24))
    }
}

fn area(r: &[f64; 4]) -> f64 {
    f64::max(0.0, r[2] - r[0]) * f64::max(0.0, r[3] - r[1])
}

/// Area of the overlap of two rectangles (0 when they only touch).
fn inter(a: &[f64; 4], b: &[f64; 4]) -> f64 {
    let w = a[2].min(b[2]) - a[0].max(b[0]);
    let h = a[3].min(b[3]) - a[1].max(b[1]);
    if w > EPS && h > EPS {
        w * h
    } else {
        0.0
    }
}

/// `outer` holds `inner` completely (touching edges allowed).
fn contains(outer: &[f64; 4], inner: &[f64; 4]) -> bool {
    outer[0] <= inner[0] + EPS && outer[1] <= inner[1] + EPS && outer[2] >= inner[2] - EPS && outer[3] >= inner[3] - EPS
}

fn px(v: f64) -> String {
    format!("{}", v.round())
}

/// Text that has to fit a space: `(text, px size before font scale, bold, space in px)`.
type Fit = (String, f64, bool, f64);

/// The texts of one box item and the width each has. Paddings are what `render` uses.
fn fits(doc: &Doc, e: &Entry) -> Vec<Fit> {
    let it = &doc.items[e.index];
    let [x1, y1, x2, y2] = e.rect;
    let (w, h) = (x2 - x1, y2 - y1);
    let label = unescape(&it.label);
    let plain = unescape(it.label.strip_prefix('*').unwrap_or(&it.label));
    let (parts, _) = parts_of(&it.label);
    let one = |size: f64, bold: bool, space: f64| -> Vec<Fit> { vec![(label.clone(), size, bold, space)] };
    let cells = |size: f64, space: f64| -> Vec<Fit> { parts.iter().map(|p| (p.t.clone(), size, p.on, space)).collect() };
    match it.op.as_str() {
        "b" => one(it.size.unwrap_or(14.0), false, w - 16.0),
        "btn" => one(14.0, true, w - 16.0),
        "i" => one(13.0, false, w - 12.0),
        "o" | "av" => one(f64::min(14.0, h * 0.4), true, w * 0.7),
        "in" => one(14.0, false, w - 24.0),
        "search" => one(14.0, false, w - (h / 2.0 + 18.0) - 12.0),
        "chk" | "radio" => vec![(plain, 14.0, false, w - f64::min(h, 18.0) - 9.0)],
        "tog" => vec![(plain, 14.0, false, w - 38.0 - 8.0)],
        "list" => cells(14.0, w - 42.0),
        "card" => one(14.0, true, w - 24.0),
        "seg" => cells(13.0, w / parts.len().max(1) as f64 - 16.0),
        "sel" => one(14.0, false, w - 40.0),
        "chip" => one(12.0, false, w - 16.0),
        "badge" => one(11.0, true, w - 8.0),
        "modal" => {
            let mut v = Vec::new();
            if let Some(p) = parts.first() {
                v.push((p.t.clone(), 17.0, true, w - 32.0));
            }
            if let Some(p) = parts.get(1) {
                v.push((p.t.clone(), 13.0, false, w - 32.0));
            }
            if parts.len() > 2 {
                let bw = w / (parts.len() - 2) as f64;
                for p in &parts[2..] {
                    v.push((p.t.clone(), 14.0, p.on, bw - 16.0));
                }
            }
            v
        }
        "sheet" => one(16.0, true, w - 32.0),
        "toast" => one(13.0, false, w - 24.0),
        "menu" => parts.iter().filter(|p| p.on || p.t != "-").map(|p| (p.t.clone(), 14.0, p.on, w - 28.0)).collect(),
        "tip" => one(13.0, false, w - 16.0),
        "table" => parts.iter().map(|p| (p.t.clone(), 12.0, true, w / parts.len().max(1) as f64 - 20.0)).collect(),
        "side" => cells(13.0, w - 44.0 - 8.0),
        "nav" => {
            let mut v = Vec::new();
            if let Some(p) = parts.first() {
                v.push((p.t.clone(), 16.0, true, w - 144.0));
            }
            for p in parts.iter().skip(1).take(2) {
                v.push((p.t.clone(), 14.0, false, w / 3.0));
            }
            v
        }
        "tabs" => cells(10.5, w / parts.len().max(1) as f64 - 4.0),
        "status" => one(13.0, true, w - 104.0),
        _ => Vec::new(),
    }
}

/// `parts/a.wf ` before a `line N` of an included file, nothing for the top file.
fn file_prefix(file: &Option<String>) -> String {
    file.as_deref().map(|f| format!("{} ", f)).unwrap_or_default()
}

/// `"file":"parts/a.wf",` for an included file (with the comma), nothing for the top file.
fn json_file(key: &str, file: &Option<String>) -> String {
    file.as_deref().map(|f| format!("\"{}\":{},", key, json_str(f))).unwrap_or_default()
}

fn push(doc: &Doc, out: &mut Vec<Finding>, kind: Kind, e: &Entry, msg: String, other: Option<&Entry>) {
    out.push(Finding {
        kind,
        file: e.file.clone(),
        line: e.line,
        stmt: e.stmt.clone(),
        msg,
        other_line: other.map(|o| o.line),
        other_file: other.and_then(|o| o.file.clone()),
        other_op: other.map(|o| o.op.clone()),
        seq: doc.items[e.index].seq,
    });
}

/// Lays `doc` out in `style` (empty = the document's own) and finds problems.
/// `measure` gives real glyph widths; without it text widths are estimated
/// (see `layout::EST_EM`).
pub fn check(doc: &Doc, style: &str, measure: Option<Measure>) -> Report {
    check_with(doc, style, measure, None)
}

/// Like [`check`]. With `glyphs` (`(text, font family list, bold)` gives the characters the
/// font cannot draw) every item whose text has such characters also gets a warning.
pub fn check_with(doc: &Doc, style: &str, measure: Option<Measure>, glyphs: Option<Glyphs>) -> Report {
    let want = if style.is_empty() { None } else { Some(style) };
    let (name, st) = resolve(doc, want);
    let lay = layout_with(doc, name, &st, measure);
    // the render warnings include the parser's and the layout's
    let mut warnings = render_doc(doc, &Opts { style: want.map(String::from), ..Opts::default() }).warnings;
    // in the order of the expanded document (the sort is stable: warnings of one line keep
    // their order; an included file's warnings stand where its `use` is)
    let rank = doc.rank_map();
    let pos = |file: &Option<String>, line: usize| if line == 0 { 0 } else { rank.get(&(file.clone(), line)).copied().unwrap_or(usize::MAX) };
    // a warning knows its own place (`seq`), so a file included twice keeps each inclusion's warnings apart
    let wpos = |w: &Warning| if w.seq > 0 { w.seq } else { pos(&w.file, w.line) };
    warnings.sort_by_key(|w| wpos(w));

    let mut findings: Vec<Finding> = Vec::new();
    let live: Vec<&Entry> = lay.entries.iter().filter(|e| !e.skipped).collect();
    let (cw, ch) = (lay.w, lay.h);

    // characters the font cannot draw: one warning per distinct character per item
    if let (Some(glyphs), false) = (glyphs, st.blocks) {
        for e in &live {
            let mut texts: Vec<(String, bool)> = fits(doc, e).into_iter().map(|(t, _, bold, _)| (t, bold)).collect();
            if e.is_point() {
                texts.push((unescape(&doc.items[e.index].label), e.op == "h"));
            }
            let mut seen: Vec<char> = Vec::new();
            for (text, bold) in texts {
                let t = if st.upper { text.to_uppercase() } else { text };
                let (family, missing) = glyphs(&t, st.font, bold);
                for c in missing {
                    if !seen.contains(&c) {
                        seen.push(c);
                        let mut w = Warning::new(e.line, &e.stmt, format!("no glyph for \"{}\" (U+{:04X}) in font \"{}\"; it is not drawn", c, c as u32, family))
                            .in_file(e.file.clone())
                            .span(c.to_string())
                            .label("not in the font")
                            .help(format!("use a character that \"{}\" has, or another font", family));
                        w.seq = doc.items[e.index].seq;
                        warnings.push(w);
                    }
                }
            }
        }
        warnings.sort_by_key(|w| wpos(w));
    }

    // outside the canvas
    for e in &live {
        if e.op == "dim" || e.op == "blur" {
            continue;
        }
        let r = e.rect;
        if e.is_point() && r[2] - r[0] <= EPS {
            continue;
        }
        let strict = e.is_line() || e.is_point();
        let fully = if strict {
            r[2] < -EPS || r[0] > cw + EPS || r[3] < -EPS || r[1] > ch + EPS
        } else {
            r[2] <= EPS || r[0] >= cw - EPS || r[3] <= EPS || r[1] >= ch - EPS
        };
        let partly = r[0] < -EPS || r[1] < -EPS || r[2] > cw + EPS || r[3] > ch + EPS;
        if fully {
            push(doc, &mut findings, Kind::Outside, e, format!("{} is fully outside the canvas ({}x{})", desc(e), px(cw), px(ch)), None);
        } else if partly {
            push(doc, &mut findings, Kind::Outside, e, format!("{} is partly outside the canvas ({}x{})", desc(e), px(cw), px(ch)), None);
        }
    }

    // hidden and overlap: pairs of box items that are not overlays
    let mut boxes: Vec<(usize, &Entry)> = live
        .iter()
        .enumerate()
        .filter(|(_, e)| !e.overlay && !e.is_point() && !e.is_line())
        .map(|(paint, e)| (paint, *e))
        .collect();
    boxes.sort_by(|a, b| a.1.rect[0].partial_cmp(&b.1.rect[0]).unwrap_or(std::cmp::Ordering::Equal));
    let mut pairs = 0usize;
    let mut pairs_capped = false;
    'outer: for i in 0..boxes.len() {
        for j in (i + 1)..boxes.len() {
            let ((pa, a), (pb, b)) = (boxes[i], boxes[j]);
            if b.rect[0] >= a.rect[2] - EPS {
                break; // sorted by left edge: nothing further right touches `a`
            }
            if inter(&a.rect, &b.rect) == 0.0 {
                continue;
            }
            if a.docked && b.docked {
                continue;
            }
            pairs += 1;
            if findings.len() > MAX_FINDINGS {
                break 'outer;
            }
            if pairs > MAX_PAIRS {
                pairs_capped = true;
                break 'outer;
            }
            let ((_, early), (_, late)) = if pa < pb { ((pa, a), (pb, b)) } else { ((pb, b), (pa, a)) };
            // a bar painted after an item can hide it
            if late.docked && !early.docked && !contains(&early.rect, &late.rect) {
                let share = inter(&early.rect, &late.rect) / area(&early.rect).max(EPS);
                let pct = ((share * 100.0).round() as i64).clamp(1, 100);
                push(doc, &mut findings, Kind::Hidden, early, format!("{} is {}% hidden under {}", desc(early), pct, late.op), Some(late));
                continue;
            }
            if contains(&a.rect, &b.rect) || contains(&b.rect, &a.rect) {
                continue;
            }
            // different layers: the higher one is drawn over the lower on purpose
            if a.z != b.z {
                continue;
            }
            // reported at the statement that comes later in the source
            let (first, second) = if a.index < b.index { (a, b) } else { (b, a) };
            push(doc, &mut findings, Kind::Overlap, second, format!("{} overlaps {}", desc(second), desc(first)), Some(first));
        }
    }

    // text that does not fit
    for e in &live {
        if e.op == "dim" || e.op == "blur" {
            continue;
        }
        if e.is_point() {
            if e.rect[2] > cw + SLACK {
                push(
                    doc,
                    &mut findings,
                    Kind::TextOverflow,
                    e,
                    format!("{} runs past the right edge (ends at {}, the canvas is {} wide)", desc(e), px(e.rect[2]), px(cw)),
                    None,
                );
            }
            continue;
        }
        if e.is_line() {
            continue;
        }
        for (text, size, bold, space) in fits(doc, e) {
            if text.is_empty() {
                continue;
            }
            let tw = text_width(&text, size * st.fs, bold, &st, measure);
            if tw > 0.0 && tw > space + SLACK {
                let what = if text == e.label { desc(e) } else { format!("{} part \"{}\"", e.op, cut(&text, 24)) };
                push(
                    doc,
                    &mut findings,
                    Kind::TextOverflow,
                    e,
                    format!("{} text is {}px wide, {}px fit", what, px(tw), px(f64::max(0.0, space))),
                    None,
                );
            }
        }
    }

    let kind_rank = |k: Kind| match k {
        Kind::Overlap => 0,
        Kind::Outside => 1,
        Kind::TextOverflow => 2,
        Kind::Hidden => 3,
    };
    findings.sort_by(|a, b| pos(&a.file, a.line).cmp(&pos(&b.file, b.line)).then(kind_rank(a.kind).cmp(&kind_rank(b.kind))));
    if findings.len() > MAX_FINDINGS {
        let total = findings.len();
        findings.truncate(MAX_FINDINGS);
        warnings.push(Warning::new(0, "", format!("check: {}+ findings, only the first {} are listed", total.min(MAX_FINDINGS + 1), MAX_FINDINGS)));
    }

    if pairs_capped {
        warnings.push(Warning::new(0, "", format!("check: overlap scan stopped after {} pairs; later overlaps are not listed", MAX_PAIRS)));
    }

    let items: Vec<ReportItem> = live
        .iter()
        .map(|e| ReportItem { file: e.file.clone(), line: e.line, op: e.op.clone(), label: e.label.clone(), rect: e.rect, z: e.z, docked: e.docked, overlay: e.overlay })
        .collect();
    let mut report = Report {
        style: name.to_string(),
        w: cw,
        h: ch,
        width_method: if measure.is_some() { "glyphs" } else { "estimate" },
        warnings,
        items,
        findings,
        summary: Summary::default(),
        sources: doc.sources.clone(),
        order: doc.order.clone(),
        name: None,
    };
    report.recount();
    report
}

fn r1(v: f64) -> f64 {
    let r = (v * 10.0).round() / 10.0;
    if r == 0.0 || !r.is_finite() {
        0.0
    } else {
        r
    }
}

fn num(v: f64) -> String {
    format!("{}", r1(v))
}

/// A JSON string literal with every character that needs it escaped.
pub fn json_str(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 || c == '\u{7f}' || c == '\u{2028}' || c == '\u{2029}' => {
                o.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

impl Report {
    /// Recomputes the summary (call after changing `warnings`).
    pub fn recount(&mut self) {
        let mut s = Summary { warnings: self.warnings.len(), items: self.items.len(), ..Summary::default() };
        for f in &self.findings {
            match f.kind {
                Kind::Overlap => s.overlap += 1,
                Kind::Outside => s.outside += 1,
                Kind::TextOverflow => s.text_overflow += 1,
                Kind::Hidden => s.hidden += 1,
            }
        }
        self.summary = s;
    }

    /// Adds warnings found outside the document (command line options).
    pub fn add_warnings(&mut self, mut extra: Vec<Warning>) {
        extra.append(&mut self.warnings);
        self.warnings = extra;
        self.recount();
    }

    /// 0 = clean, 3 = only warnings, 4 = findings.
    pub fn exit_code(&self) -> i32 {
        if self.summary.findings() > 0 {
            4
        } else if self.summary.warnings > 0 {
            3
        } else {
            0
        }
    }

    /// The warnings, then the findings, as diagnostics with their place in the source.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut d = diagnostics(&self.warnings, &self.sources, &self.order);
        d.extend(finding_diagnostics(&self.findings, &self.sources, &self.order, (self.w, self.h)));
        for x in d.iter_mut().filter(|x| x.file.is_none() && x.line > 0) {
            x.file = self.name.clone();
        }
        d
    }

    /// Plain text, see [`Report::text_color`].
    pub fn human(&self) -> String {
        self.text_color(false)
    }

    /// Each warning, then each finding, as a rustc-style diagnostic and a blank line,
    /// then the summary line. ANSI colours in the diagnostics only when `color`.
    pub fn text_color(&self, color: bool) -> String {
        let mut o = String::new();
        for d in self.diagnostics() {
            o += &d.format(color);
            o.push('\n');
        }
        let s = &self.summary;
        o += &format!(
            "check: {} findings ({} overlap, {} outside, {} text-overflow, {} hidden), {} warnings, {} items, width: {}\n",
            s.findings(),
            s.overlap,
            s.outside,
            s.text_overflow,
            s.hidden,
            s.warnings,
            s.items,
            self.width_method
        );
        o
    }

    /// One line per item: `line 3 btn [16,700,374,748] z0 docked=no`.
    pub fn items_text(&self) -> String {
        let mut o = String::new();
        for it in &self.items {
            o += &format!(
                "{}line {} {} [{},{},{},{}] z{} docked={}{}\n",
                file_prefix(&it.file),
                it.line,
                it.op,
                num(it.rect[0]),
                num(it.rect[1]),
                num(it.rect[2]),
                num(it.rect[3]),
                num(it.z),
                if it.docked { "yes" } else { "no" },
                if it.overlay { " overlay=yes" } else { "" }
            );
        }
        o
    }

    /// The report as one JSON object (version 1).
    pub fn json(&self) -> String {
        let mut o = String::new();
        o += &format!("{{\"version\":1,\"style\":{},\"canvas\":{{\"w\":{},\"h\":{}}},", json_str(&self.style), num(self.w), num(self.h));
        o += &format!("\"width_method\":{},\"warnings\":[", json_str(self.width_method));
        let diags = self.diagnostics();
        let ws: Vec<String> = self
            .warnings
            .iter()
            .zip(&diags)
            .map(|(w, d)| {
                format!(
                    "{{{}\"line\":{},\"stmt\":{},\"msg\":{},\"kind\":{},\"severity\":{},\"column\":{},\"end_column\":{},\"source_line\":{},\"label\":{},\"help\":{}}}",
                    json_file("file", &w.file),
                    w.line,
                    json_str(&w.stmt),
                    json_str(&w.msg),
                    json_str(d.kind),
                    json_str(d.severity),
                    d.column,
                    d.end_column,
                    json_str(&d.source_line),
                    json_str(&d.label),
                    d.help.as_deref().map(json_str).unwrap_or_else(|| "null".to_string())
                )
            })
            .collect();
        o += &ws.join(",");
        o += "],\"items\":[";
        let is: Vec<String> = self
            .items
            .iter()
            .map(|i| {
                format!(
                    "{{{}\"line\":{},\"op\":{},\"label\":{},\"rect\":[{},{},{},{}],\"z\":{},\"docked\":{},\"overlay\":{}}}",
                    json_file("file", &i.file),
                    i.line,
                    json_str(&i.op),
                    json_str(&i.label),
                    num(i.rect[0]),
                    num(i.rect[1]),
                    num(i.rect[2]),
                    num(i.rect[3]),
                    num(i.z),
                    i.docked,
                    i.overlay
                )
            })
            .collect();
        o += &is.join(",");
        o += "],\"findings\":[";
        let fs: Vec<String> = self
            .findings
            .iter()
            .zip(diags.iter().skip(self.warnings.len()))
            .map(|(f, d)| {
                format!(
                    "{{\"kind\":{},{}\"line\":{},\"stmt\":{},\"msg\":{},{}\"other_line\":{},\"column\":{},\"end_column\":{},\"source_line\":{},\"label\":{},\"help\":{},\"severity\":{}}}",
                    json_str(f.kind.name()),
                    json_file("file", &f.file),
                    f.line,
                    json_str(&f.stmt),
                    json_str(&f.msg),
                    json_file("other_file", &f.other_file),
                    f.other_line.map(|l| l.to_string()).unwrap_or_else(|| "null".to_string()),
                    d.column,
                    d.end_column,
                    json_str(&d.source_line),
                    json_str(&d.label),
                    d.help.as_deref().map(json_str).unwrap_or_else(|| "null".to_string()),
                    json_str(d.severity)
                )
            })
            .collect();
        o += &fs.join(",");
        let s = &self.summary;
        o += &format!(
            "],\"summary\":{{\"findings\":{},\"overlap\":{},\"outside\":{},\"text-overflow\":{},\"hidden\":{},\"warnings\":{},\"items\":{}}}}}",
            s.findings(),
            s.overlap,
            s.outside,
            s.text_overflow,
            s.hidden,
            s.warnings,
            s.items
        );
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_strings_escape_everything_that_needs_it() {
        assert_eq!(json_str("a\"b\\c\nd\te\u{1}f"), "\"a\\\"b\\\\c\\nd\\te\\u0001f\"");
        assert_eq!(json_str("é\u{2028}"), "\"é\\u2028\"");
    }
}
