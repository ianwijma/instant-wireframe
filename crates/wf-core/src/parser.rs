//! Lexer (`statements`) and parser (`parse`).

use crate::diagnostic::did_you_mean;
use crate::limits::{self, shorten, warn_d, At};
use crate::style::{has_style, style_names};
use std::fmt;

pub const PRESETS: &[(&str, f64, f64)] = &[
    ("phone", 390.0, 844.0),
    ("tablet", 820.0, 1180.0),
    ("desktop", 1440.0, 900.0),
    ("laptop", 1280.0, 800.0),
    ("watch", 198.0, 242.0),
    ("square", 600.0, 600.0),
];

/// Ops that take four coordinates.
pub const BOX: &[&str] = &[
    "b", "i", "o", "av", "p", "l", "a", "btn", "in", "search", "chk", "radio", "tog", "slider",
    "prog", "list", "card", "video", "seg", "sel", "chip", "badge", "modal", "sheet", "toast",
    "table", "side", "ico", "chart", "kbd", "nav", "tabs", "status", "menu", "tip",
];
/// Ops that take a point.
pub const POINT: &[&str] = &["t", "n", "h"];
/// Ops that dock when they have no rectangle.
const DOCKABLE: &[&str] = &["nav", "status", "tabs", "kbd", "modal", "sheet", "toast"];
/// The colour flags, in the order of `Style::colors`.
pub const COLORS: &[&str] = &["red", "green", "blue", "orange", "gray"];
/// Named flags that are not colours.
const NAMED: &[&str] = &["b", "c", "r", "m", "f", "o", "d", "s", "n", "on", "x"];
const RADIUS_OPS: &[&str] = &["b", "i", "video", "btn", "in", "seg", "sel", "card", "modal", "sheet", "menu"];

/// Commands that draw nothing themselves: `(name, how many leading numbers)`.
/// The parser recognises these (and `BOX`, `POINT`) from this table.
pub const CONTROL: &[(&str, usize)] = &[("g", 2), ("s", 2), ("dim", 1), ("blur", 1), ("z", 1), ("style", 0), ("use", 0)];

pub const ALIAS: &[(&str, &str)] = &[
    ("box", "b"),
    ("img", "i"),
    ("text", "t"),
    ("line", "l"),
    ("arrow", "a"),
    ("note", "n"),
    ("input", "in"),
    ("button", "btn"),
    ("avatar", "av"),
    ("toggle", "tog"),
    ("check", "chk"),
    ("para", "p"),
];

/// A problem found in the source or an option. `line` is 1-based, 0 = none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warning {
    /// The included file (`use`) the statement is in; `None` = the top file.
    pub file: Option<String>,
    pub line: usize,
    pub stmt: String,
    pub msg: String,
    /// Place of the statement in the expanded document (0 = unknown), see `Doc::order`.
    pub seq: usize,
    /// The offending text to underline (`None` = the whole statement).
    pub span: Option<String>,
    /// Short text under the carets ("" = a generic one).
    pub label: String,
    /// A fix, when it is obvious.
    pub help: Option<String>,
}

impl Warning {
    /// The statement is cut to 80 characters so one huge line cannot flood the output.
    pub fn new(line: usize, stmt: &str, msg: impl Into<String>) -> Self {
        let stmt = if stmt.chars().count() > 80 {
            let head: String = stmt.chars().take(77).collect();
            format!("{}...", head)
        } else {
            stmt.to_string()
        };
        Warning { file: None, line, stmt, msg: msg.into(), seq: 0, span: None, label: String::new(), help: None }
    }

    /// The text to underline.
    pub fn span(mut self, s: impl Into<String>) -> Self {
        self.span = Some(s.into());
        self
    }

    /// The text under the carets.
    pub fn label(mut self, s: impl Into<String>) -> Self {
        self.label = s.into();
        self
    }

    /// A suggested fix.
    pub fn help(mut self, s: impl Into<String>) -> Self {
        self.help = Some(s.into());
        self
    }

    /// The same warning, placed in an included file.
    pub fn in_file(mut self, file: Option<String>) -> Self {
        self.file = file;
        self
    }
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "{}", self.msg)
        } else if let Some(file) = &self.file {
            write!(f, "{} line {}: \"{}\": {}", file, self.line, self.stmt, self.msg)
        } else {
            write!(f, "line {}: \"{}\": {}", self.line, self.stmt, self.msg)
        }
    }
}

/// Reads the files named by `use`. The core does no IO: the caller provides this.
pub trait Resolve {
    /// False when files cannot be read at all (the playground, wasm).
    fn available(&self) -> bool {
        true
    }
    /// Reads `path` as written after `use`, from the file `from` (`None` = the top file).
    /// Returns the file id shown in messages and the source, or the reason it failed.
    fn read(&self, path: &str, from: Option<&str>) -> Result<(String, String), String>;
    /// A key that is equal for two ids of one file (cycle detection).
    fn canonical(&self, id: &str) -> String {
        id.to_string()
    }
}

/// The resolver of `parse`: no files, `use` is skipped with a warning.
pub struct NoFiles;

impl Resolve for NoFiles {
    fn available(&self) -> bool {
        false
    }
    fn read(&self, _path: &str, _from: Option<&str>) -> Result<(String, String), String> {
        Err("no files".to_string())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub op: String,
    pub nums: Vec<f64>,
    /// Raw label: escapes are still in it, `unescape` runs when text is drawn.
    pub label: String,
    /// Named flags that have an effect on this command (not colours).
    pub flags: Vec<String>,
    /// `.N` text size (`t n h`).
    pub size: Option<f64>,
    /// `.pN` percent (`slider prog`).
    pub pct: Option<f64>,
    /// `.nN` count (`list table chart`).
    pub count: Option<f64>,
    /// `.rN` flag.
    pub rad: Option<f64>,
    /// Colour flag name (`red green blue orange gray`), leftmost wins.
    pub color: Option<String>,
    pub z: f64,
    /// The included file (`use`) it was written in; `None` = the top file.
    pub file: Option<String>,
    /// Source order.
    pub n: usize,
    /// 1-based source line where the statement starts.
    pub line: usize,
    /// The statement text.
    pub stmt: String,
    /// Place of the statement in the expanded document (1-based, 0 = unknown).
    pub seq: usize,
}

impl Item {
    pub fn has(&self, flag: &str) -> bool {
        self.flags.iter().any(|f| f == flag)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Doc {
    pub w: f64,
    pub h: f64,
    pub gx: f64,
    pub gy: f64,
    pub style: Option<String>,
    pub items: Vec<Item>,
    pub warnings: Vec<Warning>,
    /// `(file, line)` of every statement (`use` lines too) in the order of the expanded
    /// document. Gives warnings and findings their place when files are included.
    pub order: Vec<(Option<String>, usize)>,
    /// The text of the top file (`None`) and of each included file (its id), for diagnostics.
    pub sources: Vec<(Option<String>, String)>,
}

impl Doc {
    /// Position of each `(file, line)` in the expanded document (first one wins).
    /// Line 0 (no position) is rank 0, so it sorts first.
    pub fn rank_map(&self) -> std::collections::HashMap<(Option<String>, usize), usize> {
        let mut m = std::collections::HashMap::new();
        for (i, k) in self.order.iter().enumerate() {
            m.entry(k.clone()).or_insert(i + 1);
        }
        m
    }
}

fn put(cur: &mut String, start: &mut Option<usize>, line: usize, ch: char) {
    if start.is_none() && !ch.is_whitespace() {
        *start = Some(line);
    }
    cur.push(ch);
}

fn finish(
    cur: &mut String,
    start: &mut Option<usize>,
    line: usize,
    ctrl: &mut usize,
    unterminated: bool,
    out: &mut Vec<(usize, String)>,
    warns: &mut Vec<Warning>,
) {
    let st = cur.trim().to_string();
    let at = start.take().unwrap_or(line);
    if unterminated {
        warns.push(Warning::new(at, &st, "unterminated quote, closed at end of line").label("quote never closed").help("add a closing \" at the end of the text"));
    }
    if *ctrl > 0 {
        warns.push(Warning::new(at, &st, format!("removed {} control character(s)", ctrl)).label("control characters removed"));
        *ctrl = 0;
    }
    cur.clear();
    if !st.is_empty() {
        out.push((at, st));
    }
}

/// The lexer with its warnings.
pub(crate) fn lex(src: &str, warns: &mut Vec<Warning>) -> Vec<(usize, String)> {
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut start: Option<usize> = None;
    let mut line = 1usize;
    let mut q = false;
    let mut ctrl = 0usize;
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        match ch {
            '\r' | '\n' => {
                if ch == '\r' && chars.get(i + 1) == Some(&'\n') {
                    i += 1;
                }
                finish(&mut cur, &mut start, line, &mut ctrl, q, &mut out, warns);
                q = false;
                line += 1;
            }
            ';' if !q => finish(&mut cur, &mut start, line, &mut ctrl, false, &mut out, warns),
            '\\' => {
                put(&mut cur, &mut start, line, '\\');
                if let Some(&nx) = chars.get(i + 1) {
                    if matches!(nx, '#' | '"' | ';' | '\\') {
                        put(&mut cur, &mut start, line, nx);
                        i += 1;
                    }
                }
            }
            '"' => {
                q = !q;
                put(&mut cur, &mut start, line, ch);
            }
            '#' if !q => {
                let starts = cur.trim().is_empty();
                let before_space = chars.get(i + 1).is_none_or(|c| c.is_whitespace());
                if starts || before_space {
                    // a comment runs to the end of the line; the line end is handled above
                    while i < chars.len() && chars[i] != '\n' && chars[i] != '\r' {
                        i += 1;
                    }
                    continue;
                }
                put(&mut cur, &mut start, line, ch);
            }
            c if c.is_control() && c != '\t' => ctrl += 1,
            c => put(&mut cur, &mut start, line, c),
        }
        i += 1;
    }
    finish(&mut cur, &mut start, line, &mut ctrl, q, &mut out, warns);
    out
}

/// Splits on line ends and `;`, drops comments, keeps quoted text intact.
/// Each statement comes with the 1-based line it starts on.
pub fn statements(src: &str) -> Vec<(usize, String)> {
    lex(src, &mut Vec::new())
}

/// `^\s*,?\s*(-?\d+(?:\.\d+)?)(?=[\s,]|$)`: returns the number, its text and the rest.
fn take_num(s: &str) -> Option<(f64, &str, &str)> {
    let b = s.as_bytes();
    let skip_ws = |s: &str, mut i: usize| {
        while let Some(c) = s[i..].chars().next() {
            if c.is_whitespace() {
                i += c.len_utf8();
            } else {
                break;
            }
        }
        i
    };
    let mut i = skip_ws(s, 0);
    if b.get(i) == Some(&b',') {
        i += 1;
    }
    i = skip_ws(s, i);
    let start = i;
    if b.get(i) == Some(&b'-') {
        i += 1;
    }
    let d0 = i;
    while b.get(i).is_some_and(|c| c.is_ascii_digit()) {
        i += 1;
    }
    if i == d0 {
        return None;
    }
    if b.get(i) == Some(&b'.') && b.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
        i += 1;
        while b.get(i).is_some_and(|c| c.is_ascii_digit()) {
            i += 1;
        }
    }
    match s[i..].chars().next() {
        None => {}
        Some(c) if c == ',' || c.is_whitespace() => {}
        _ => return None,
    }
    // a digit run too long for f64 parses to infinity and is clamped later
    let v: f64 = s[start..i].parse().unwrap_or(f64::INFINITY);
    Some((v, &s[start..i], &s[i..]))
}

/// `^\.[a-z]*\d*$` with at least one character after the dot.
fn is_flag(w: &str) -> bool {
    let b = w.as_bytes();
    if b.len() < 2 || b[0] != b'.' {
        return false;
    }
    let mut i = 1;
    while i < b.len() && b[i].is_ascii_lowercase() {
        i += 1;
    }
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    i == b.len()
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

fn digits_value(s: &str) -> f64 {
    s.parse().unwrap_or(f64::INFINITY)
}

/// Does the named flag do something on this command?
fn named_applies(op: &str, f: &str) -> bool {
    let is_pt = POINT.contains(&op);
    match f {
        "b" => matches!(op, "t" | "n"),
        "c" | "r" => is_pt,
        "m" => matches!(op, "t" | "h"),
        "f" => matches!(op, "b" | "i" | "video" | "o" | "chip"),
        "o" => matches!(op, "b" | "i" | "video"),
        "d" => matches!(op, "b" | "i" | "video" | "l" | "a"),
        "s" => op == "btn",
        "n" => op == "a",
        "x" => op == "list",
        "on" => matches!(op, "chk" | "radio" | "tog"),
        _ => COLORS.contains(&f) && (is_pt || BOX.contains(&op)),
    }
}

/// Every command name the parser recognises, with its aliases (box, point and
/// control commands). For the test suite's coverage check.
#[doc(hidden)]
pub fn commands() -> Vec<(&'static str, Vec<&'static str>)> {
    BOX.iter()
        .chain(POINT)
        .copied()
        .chain(CONTROL.iter().map(|(n, _)| *n))
        .map(|n| (n, ALIAS.iter().filter(|(_, to)| *to == n).map(|(from, _)| *from).collect()))
        .collect()
}

/// The flags a command honours, written as in source: `.b`, `.red`, and the
/// typed amounts `.N` `.zN` `.rN` `.pN` `.nN`. For the test suite's coverage check.
#[doc(hidden)]
pub fn flags_for(op: &str) -> Vec<String> {
    if !BOX.contains(&op) && !POINT.contains(&op) && op != "dim" && op != "blur" {
        return Vec::new();
    }
    let mut v: Vec<String> = NAMED.iter().chain(COLORS).filter(|f| named_applies(op, f)).map(|f| format!(".{}", f)).collect();
    v.push(".zN".to_string());
    if RADIUS_OPS.contains(&op) {
        v.push(".rN".to_string());
    }
    if matches!(op, "slider" | "prog") {
        v.push(".pN".to_string());
    }
    if matches!(op, "list" | "table" | "chart" | "menu") {
        v.push(".nN".to_string());
    }
    if takes_size(op) {
        v.push(".N".to_string());
    }
    v
}

/// Which of the typed amounts a command takes: `.N` text size.
fn takes_size(op: &str) -> bool {
    POINT.contains(&op) || op == "b"
}

/// Scans trailing flag words right to left and fills `it`. Stops at the first
/// word that is not a known flag. Returns nothing; the words left are the label.
fn scan_flags(words: &mut Vec<&str>, it: &mut Item, at: &At, warns: &mut Vec<Warning>) {
    let op = it.op.clone();
    while let Some(&w) = words.last() {
        if !is_flag(w) {
            break;
        }
        let f = &w[1..];
        let typed = match f.as_bytes()[0] {
            c @ (b'z' | b'r' | b'p' | b'n') if all_digits(&f[1..]) => Some((c as char, &f[1..])),
            _ => None,
        };
        let plain = all_digits(f);
        let named = NAMED.contains(&f) || COLORS.contains(&f);
        if typed.is_none() && !plain && !named {
            let known: Vec<String> = NAMED.iter().chain(COLORS).map(|n| format!(".{}", n)).collect();
            let help = did_you_mean(w, known.iter().map(String::as_str)).unwrap_or_else(|| format!("write \\{} to keep it as label text", w));
            warn_d(
                warns,
                at,
                format!("unknown flag \"{}\" on {}, kept as label text (write \\{} to make it plain text)", w, op, w),
                w,
                "unknown flag",
                Some(help),
            );
            break;
        }
        let no_effect = |warns: &mut Vec<Warning>| warn_d(warns, at, format!("flag \"{}\" has no effect on {}", w, op), w, "no effect here", None);
        let from = warns.len();
        if let Some((kind, digits)) = typed {
            let v = digits_value(digits);
            match kind {
                'z' => it.z = limits::clamp(v, -limits::MAX_LAYER, limits::MAX_LAYER, "layer", digits, at, warns),
                'r' if RADIUS_OPS.contains(&op.as_str()) => {
                    it.rad = Some(limits::clamp(v, 0.0, limits::MAX_RADIUS, "radius", digits, at, warns))
                }
                'p' if matches!(op.as_str(), "slider" | "prog") => {
                    it.pct = Some(limits::clamp(v, 0.0, limits::PCT_MAX, "percent", digits, at, warns))
                }
                'n' if matches!(op.as_str(), "list" | "table" | "chart" | "menu") => {
                    it.count = Some(limits::clamp(v, 0.0, limits::COUNT_MAX, "count", digits, at, warns))
                }
                _ => no_effect(warns),
            }
        } else if plain {
            if takes_size(&op) {
                it.size = Some(limits::clamp(digits_value(f), limits::TEXT_MIN, limits::TEXT_MAX, "text size", f, at, warns));
            } else if matches!(op.as_str(), "slider" | "prog") {
                warn_d(warns, at, format!("\"{}\" is a text size; use .p{}", w, f), w, "this is a text size", Some(format!("use .p{} for a percent", f)));
            } else if matches!(op.as_str(), "list" | "table" | "chart" | "menu") {
                warn_d(warns, at, format!("\"{}\" is a text size; use .n{}", w, f), w, "this is a text size", Some(format!("use .n{} for a count", f)));
            } else {
                no_effect(warns);
            }
        } else if !named_applies(&op, f) {
            no_effect(warns);
        } else if COLORS.contains(&f) {
            it.color = Some(f.to_string());
        } else {
            it.flags.push(f.to_string());
        }
        for x in &mut warns[from..] {
            x.span = Some(w.to_string());
        }
        words.pop();
    }
}

/// `\.jpg` -> `.jpg` for a word shaped like a flag.
fn unescape_flag_word(w: &str) -> &str {
    match w.strip_prefix('\\') {
        Some(rest) if is_flag(rest) => rest,
        _ => w,
    }
}

/// Ends in an unescaped `"`?
fn ends_with_open_quote(s: &str) -> bool {
    if !s.ends_with('"') {
        return false;
    }
    let slashes = s[..s.len() - 1].bytes().rev().take_while(|&b| b == b'\\').count();
    slashes % 2 == 0
}

pub fn parse(src: &str) -> Doc {
    parse_capped(src, limits::MAX_SOURCE, limits::MAX_STATEMENTS)
}

/// Like [`parse`], with files for `use`. `name` is the id of the top file as shown
/// in messages (`None` for text that is not a file).
pub fn parse_with(src: &str, name: Option<&str>, res: &dyn Resolve) -> Doc {
    parse_inner(src, name, res, limits::MAX_SOURCE, limits::MAX_STATEMENTS)
}

pub(crate) fn parse_capped(src: &str, max_src: usize, max_stmts: usize) -> Doc {
    parse_inner(src, None, &NoFiles, max_src, max_stmts)
}

/// Cuts a source to `max_src` bytes at a character boundary, with a warning.
fn cap_source<'a>(src: &'a str, max_src: usize, at: &At, warns: &mut Vec<Warning>) -> &'a str {
    if src.len() <= max_src {
        return src;
    }
    let mut cut = max_src;
    while !src.is_char_boundary(cut) {
        cut -= 1;
    }
    warn_d(warns, at, format!("source size: you entered {} bytes, using {}", src.len(), cut), "", "source cut here", Some(format!("the source is at most {} bytes", max_src)));
    &src[..cut]
}

/// One step of the statement list after `use` is spliced in.
enum Flat {
    Stmt { file: Option<String>, line: usize, st: String, seq: usize },
    /// A warning found while splicing, kept in place so the order stays the source order.
    Warn(Warning),
    /// An included file starts / ends (the layer of the includer is restored at the end).
    Enter,
    Leave,
}

/// `use PATH`: the path, quotes stripped. `None` when the statement is not a `use`.
fn use_path(st: &str) -> Option<&str> {
    let (op, rest) = match st.find(char::is_whitespace) {
        Some(i) => (&st[..i], st[i..].trim()),
        None => (st, ""),
    };
    if !op.eq_ignore_ascii_case("use") {
        return None;
    }
    Some(if rest.len() >= 2 && rest.starts_with('"') && rest.ends_with('"') { &rest[1..rest.len() - 1] } else { rest })
}

struct Splicer<'a> {
    res: &'a dyn Resolve,
    out: Vec<Flat>,
    /// Statements kept so far (not counting `use`); splicing stops past the statement cap.
    count: usize,
    max_src: usize,
    max_stmts: usize,
    /// `(id, key)` of the named files being read, outermost first.
    chain: Vec<(String, String)>,
    /// The text of each included file read so far (by id), for diagnostics.
    sources: Vec<(Option<String>, String)>,
    /// `(file, line)` of every statement in expanded order.
    order: Vec<(Option<String>, usize)>,
    /// Inclusions made so far, capped at `limits::MAX_USE_FILES`.
    files: usize,
}

impl Splicer<'_> {
    fn splice(&mut self, stmts: Vec<(usize, String)>, file: Option<&str>, depth: usize) {
        for (line, st) in stmts {
            self.order.push((file.map(String::from), line));
            let seq = self.order.len();
            let Some(path) = use_path(&st) else {
                self.count += 1;
                self.out.push(Flat::Stmt { file: file.map(String::from), line, st, seq });
                continue;
            };
            if self.count > self.max_stmts {
                // the statement cap is reported once, by the parser
                break;
            }
            let at = At { line, stmt: &st, file, seq };
            let mut w: Vec<Warning> = Vec::new();
            self.include(path, &at, file, depth, &mut w);
            self.out.extend(w.into_iter().map(Flat::Warn));
        }
    }

    /// Reads one file and splices it in place; every problem is a warning in `w`.
    fn include(&mut self, path: &str, at: &At, from: Option<&str>, depth: usize, w: &mut Vec<Warning>) {
        if path.is_empty() {
            warn_d(w, at, "use needs a file path", "use", "no file named", Some("the form is `use \"path/to/file.wf\"`".to_string()));
            return;
        }
        // only `.wf` files are included; checked on the text, before any file is touched
        let is_wf = std::path::Path::new(path).extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("wf"));
        if !is_wf {
            warn_d(w, at, format!("use only takes .wf files; \"{}\" skipped", path), path, "not a .wf file", Some("name the file with the extension `.wf`".to_string()));
            return;
        }
        if !self.res.available() {
            warn_d(w, at, "use needs files; not available here", path, "files are not available here", None);
            return;
        }
        if depth >= limits::MAX_USE_DEPTH {
            warn_d(w, at, format!("use: too deep (more than {} nested files)", limits::MAX_USE_DEPTH), path, "nested too deep", None);
            return;
        }
        if self.files >= limits::MAX_USE_FILES {
            // one warning, the later ones are skipped silently
            if self.files == limits::MAX_USE_FILES {
                self.files += 1;
                warn_d(w, at, format!("use: more than {} included files, the rest are skipped", limits::MAX_USE_FILES), path, "too many files", None);
            }
            return;
        }
        self.files += 1;
        let (id, src) = match self.res.read(path, from) {
            Ok(r) => r,
            Err(reason) => {
                warn_d(w, at, format!("use: cannot read \"{}\": {}", path, reason), path, "cannot read this file", None);
                return;
            }
        };
        let key = self.res.canonical(&id);
        if let Some(i) = self.chain.iter().position(|(_, k)| *k == key) {
            let mut names: Vec<&str> = self.chain[i..].iter().map(|(n, _)| n.as_str()).collect();
            names.push(&id);
            warn_d(w, at, format!("use cycle: {}", names.join(" -> ")), path, "this file includes itself", None);
            return;
        }
        let mut lex_warns: Vec<Warning> = Vec::new();
        let in_file = At { line: 0, stmt: "", file: Some(&id), seq: 0 };
        let src = cap_source(&src, self.max_src, &in_file, &mut lex_warns);
        if !self.sources.iter().any(|(f, _)| f.as_deref() == Some(id.as_str())) {
            self.sources.push((Some(id.clone()), src.to_string()));
        }
        let stmts = lex(src, &mut lex_warns);
        self.out.push(Flat::Enter);
        self.out.extend(lex_warns.into_iter().map(|x| Flat::Warn(x.in_file(Some(id.clone())))));
        self.chain.push((id.clone(), key));
        self.splice(stmts, Some(&id), depth + 1);
        self.chain.pop();
        self.out.push(Flat::Leave);
    }
}

fn parse_inner(src: &str, name: Option<&str>, res: &dyn Resolve, max_src: usize, max_stmts: usize) -> Doc {
    let mut doc = Doc { w: 390.0, h: 844.0, gx: 0.0, gy: 0.0, style: None, items: vec![], warnings: vec![], order: vec![], sources: vec![] };
    let mut warns: Vec<Warning> = Vec::new();
    let src = cap_source(src, max_src, &At::NONE, &mut warns);
    let stmts = lex(src, &mut warns);
    let mut sp = Splicer { res, out: Vec::new(), count: 0, max_src, max_stmts, chain: Vec::new(), sources: vec![(None, src.to_string())], order: Vec::new(), files: 0 };
    if let Some(n) = name {
        sp.chain.push((n.to_string(), res.canonical(n)));
    }
    sp.splice(stmts, None, 0);
    let total = sp.count;
    doc.order = std::mem::take(&mut sp.order);
    doc.sources = std::mem::take(&mut sp.sources);
    let mut z = 0.0;
    let mut saved_z: Vec<f64> = Vec::new();
    let mut blurs = 0usize;
    let mut idx = 0usize;
    for flat in sp.out {
        let (file, line, st, seq) = match flat {
            Flat::Warn(w) => {
                warns.push(w);
                continue;
            }
            Flat::Enter => {
                saved_z.push(z);
                continue;
            }
            Flat::Leave => {
                z = saved_z.pop().unwrap_or(z);
                continue;
            }
            Flat::Stmt { file, line, st, seq } => (file, line, st, seq),
        };
        if idx >= max_stmts {
            warn_d(&mut warns, &At::NONE, format!("statements: you entered {}, using {}", total, max_stmts), "", "", Some(format!("the allowed size is {} statements", max_stmts)));
            break;
        }
        idx += 1;
        let at = At { line, stmt: &st, file: file.as_deref(), seq };
        let (op_raw, rest) = match st.find(char::is_whitespace) {
            Some(i) => (&st[..i], st[i..].trim_start()),
            None => (&st[..], ""),
        };
        let mut op = op_raw.to_ascii_lowercase();
        if let Some((_, to)) = ALIAS.iter().find(|(from, _)| *from == op) {
            op = to.to_string();
        }
        // an included file cannot set the canvas: its own size, grid and style are ignored
        if file.is_some() {
            let is_size = op.split_once('x').is_some_and(|(a, b)| all_digits(a) && all_digits(b));
            if is_size || PRESETS.iter().any(|(n, _, _)| *n == op) || matches!(op.as_str(), "s" | "g" | "style") {
                continue;
            }
        }
        if let Some((a, b)) = op.split_once('x') {
            if all_digits(a) && all_digits(b) {
                let (w, h) = limits::canvas(digits_value(a), digits_value(b), a, b, &at, &mut warns);
                doc.w = w;
                doc.h = h;
                continue;
            }
        }
        if let Some((_, w, h)) = PRESETS.iter().find(|(n, _, _)| *n == op) {
            doc.w = *w;
            doc.h = *h;
            continue;
        }
        let is_box = BOX.contains(&op.as_str());
        let is_point = POINT.contains(&op.as_str());
        let want = if is_box {
            4
        } else if is_point {
            2
        } else if let Some(&(_, n)) = CONTROL.iter().find(|(c, _)| *c == op) {
            n
        } else {
            0
        };
        let mut nums: Vec<f64> = Vec::new();
        let mut toks: Vec<&str> = Vec::new();
        let mut r = rest;
        while nums.len() < want {
            match take_num(r) {
                Some((v, tok, tail)) => {
                    nums.push(v);
                    toks.push(tok);
                    r = tail;
                }
                None => break,
            }
        }
        if op == "s" {
            if nums.len() == 2 {
                let (w, h) = limits::canvas(nums[0], nums[1], toks[0], toks[1], &at, &mut warns);
                doc.w = w;
                doc.h = h;
            } else {
                warn_d(&mut warns, &at, "needs W H", "", "needs two numbers", Some("the form is `s W H`, for example `s 390 844`".to_string()));
            }
            continue;
        }
        if op == "g" {
            if nums.len() == 2 {
                doc.gx = limits::clamp_grid(nums[0], "grid GX", toks[0], &at, &mut warns);
                doc.gy = limits::clamp_grid(nums[1], "grid GY", toks[1], &at, &mut warns);
            } else {
                warn_d(&mut warns, &at, "needs GX GY", "", "needs two numbers", Some("the form is `g GX GY`, for example `g 8 8`".to_string()));
            }
            continue;
        }
        if op == "z" {
            z = match nums.first() {
                Some(&v) => limits::clamp(v, -limits::MAX_LAYER, limits::MAX_LAYER, "layer", toks[0], &at, &mut warns),
                None => {
                    warn_d(&mut warns, &at, "needs a layer number; using 0", "", "needs a number", Some("the form is `z N`, for example `z 1`".to_string()));
                    0.0
                }
            };
            continue;
        }
        if op == "style" {
            let name = rest.trim();
            if has_style(name) {
                doc.style = Some(name.to_string());
            } else {
                warn_d(
                    &mut warns,
                    &at,
                    format!("unknown style \"{}\"; valid: {}", shorten(name), style_names().join(", ")),
                    name,
                    "not a known style",
                    did_you_mean(name, style_names()),
                );
            }
            continue;
        }
        if want == 4 && nums.len() != 4 {
            // all four or docked
            if DOCKABLE.contains(&op.as_str()) && !nums.is_empty() {
                warn_d(
                    &mut warns,
                    &at,
                    format!(
                        "has {} number(s); 4 are needed for a rectangle, so it is docked and the numbers are label text",
                        nums.len()
                    ),
                    op_raw,
                    "needs 4 numbers or none",
                    Some(format!("write all four, `{} x1 y1 x2 y2`, or none to dock it", op_raw)),
                );
            }
            nums.clear();
            toks.clear();
            r = rest;
        } else if want == 2 && nums.len() != 2 && is_point {
            warn_d(&mut warns, &at, "needs x y", op_raw, "needs x and y", Some(format!("the form is `{} x y text`", op_raw)));
            continue;
        }
        if want == 0 {
            let mut known: Vec<&str> = BOX.iter().chain(POINT).copied().chain(CONTROL.iter().map(|(n, _)| *n)).chain(ALIAS.iter().map(|(a, _)| *a)).collect();
            known.extend(PRESETS.iter().map(|(n, _, _)| *n));
            warn_d(
                &mut warns,
                &at,
                format!("unknown command \"{}\"", shorten(&op)),
                op_raw,
                "not a known element",
                did_you_mean(&op, known),
            );
            continue;
        }
        if op == "dim" {
            if let Some(v) = nums.first_mut() {
                *v = limits::clamp(*v, 0.0, limits::PCT_MAX, "dim", toks[0], &at, &mut warns);
            }
        } else if op == "blur" {
            blurs += 1;
            if blurs > limits::MAX_BLURS {
                warn_d(
                    &mut warns,
                    &at,
                    format!("blur: only the first {} blur statements are used, this one is ignored", limits::MAX_BLURS),
                    op_raw,
                    "ignored",
                    Some(format!("use at most {} blur statements", limits::MAX_BLURS)),
                );
                continue;
            }
            if let Some(v) = nums.first_mut() {
                *v = limits::clamp(*v, 0.0, limits::BLUR_MAX, "blur radius", toks[0], &at, &mut warns);
            }
        } else {
            for (v, tok) in nums.iter_mut().zip(&toks) {
                *v = limits::clamp(*v, -limits::MAX_COORD, limits::MAX_COORD, "coordinate", tok, &at, &mut warns);
            }
        }
        let mut it = Item {
            op,
            nums,
            z,
            file: file.clone(),
            n: doc.items.len(),
            line,
            seq,
            stmt: st.clone(),
            ..Item::default()
        };
        let mut words: Vec<&str> = r.split_whitespace().collect();
        scan_flags(&mut words, &mut it, &at, &mut warns);
        let words: Vec<&str> = words.into_iter().map(unescape_flag_word).collect();
        let mut label = words.join(" ");
        if label.len() >= 2 && label.starts_with('"') && ends_with_open_quote(&label) {
            label = label[1..label.len() - 1].to_string();
        }
        it.label = label;
        doc.items.push(it);
    }
    doc.warnings = warns;
    doc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_cap_cuts_at_char_boundary() {
        let d = parse_capped("t 1 1 ééééé", 10, 100);
        assert!(d.warnings.iter().any(|w| w.msg.starts_with("source size: you entered 16 bytes, using 10")));
        // a cap in the middle of a character backs up to the boundary
        let d = parse_capped("t 1 1 ééééé", 9, 100);
        assert!(d.warnings.iter().any(|w| w.msg.ends_with("using 8")));
        assert_eq!(d.items.len(), 1);
    }

    #[test]
    fn included_statements_count_toward_the_cap() {
        struct One;
        impl Resolve for One {
            fn read(&self, path: &str, _from: Option<&str>) -> Result<(String, String), String> {
                Ok((path.to_string(), "t 1 1 a; t 1 1 b; t 1 1 c".to_string()))
            }
        }
        let d = parse_inner("use p.wf; t 1 1 d", None, &One, 1000, 2);
        assert_eq!(d.items.len(), 2);
        assert_eq!(d.warnings.len(), 1);
        assert_eq!(d.warnings[0].msg, "statements: you entered 4, using 2");
    }

    #[test]
    fn statement_cap() {
        let d = parse_capped("t 1 1 a; t 1 1 b; t 1 1 c", 1000, 2);
        assert_eq!(d.items.len(), 2);
        assert_eq!(d.warnings.len(), 1);
        assert_eq!(d.warnings[0].msg, "statements: you entered 3, using 2");
    }
}
