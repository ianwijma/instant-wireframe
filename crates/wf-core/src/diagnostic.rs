//! rustc-style diagnostics (decision 41): a warning with its place in the source,
//! the source line, a caret label and an optional help. Warnings stay warnings.

use crate::check::json_str;
use crate::parser::Warning;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// Always "warning".
    pub severity: &'static str,
    pub message: String,
    pub file: Option<String>,
    /// 1-based, 0 = no position.
    pub line: usize,
    /// 1-based, in chars (0 when `line` is 0).
    pub column: usize,
    /// 1-based, exclusive, in chars.
    pub end_column: usize,
    /// The raw source line (no trailing `\r\n`).
    pub source_line: String,
    pub label: String,
    pub help: Option<String>,
}

/// Display width of one character: 0 for combining marks, 2 for wide ones, else 1.
fn char_width(c: char) -> usize {
    let u = c as u32;
    match u {
        0x0300..=0x036F | 0x200D | 0xFE0F => 0,
        0x1100..=0x115F
        | 0x2E80..=0x303E
        | 0x3041..=0x33FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xA000..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F
        | 0x1F900..=0x1F9FF
        | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

impl Diagnostic {
    /// The rustc-style text, ending in a newline. ANSI colours only when `color`.
    pub fn format(&self, color: bool) -> String {
        let paint = |code: &str, s: &str| if color { format!("\x1b[{}m{}\x1b[0m", code, s) } else { s.to_string() };
        const YELLOW: &str = "1;33";
        const BLUE: &str = "1;34";
        const BOLD: &str = "1";
        let mut o = format!("{}: {}\n", paint(YELLOW, self.severity), self.message);
        if self.line == 0 {
            if let Some(h) = &self.help {
                o += &format!("  = {}: {}\n", paint(BOLD, "help"), h);
            }
            return o;
        }
        let width = self.line.to_string().len();
        let pad = " ".repeat(width);
        let bar = paint(BLUE, "|");
        let loc = self.file.as_deref().unwrap_or("<input>");
        o += &format!("{}{} {}:{}:{}\n", pad, paint(BLUE, "-->"), loc, self.line, self.column);
        o += &format!("{} {}\n", pad, bar);
        let num = paint(BLUE, &format!("{:>w$}", self.line, w = width));
        if self.source_line.is_empty() {
            o += &format!("{} {}\n", num, bar);
        } else {
            o += &format!("{} {} {}\n", num, bar, self.source_line);
        }
        let mut lead = String::new();
        for c in self.source_line.chars().take(self.column.saturating_sub(1)) {
            if c == '\t' {
                lead.push('\t');
            } else {
                lead.push_str(&" ".repeat(char_width(c)));
            }
        }
        let span: usize = self.source_line.chars().skip(self.column.saturating_sub(1)).take(self.end_column.saturating_sub(self.column)).map(char_width).sum();
        let missing = self.end_column.saturating_sub(self.column).saturating_sub(self.source_line.chars().skip(self.column.saturating_sub(1)).count());
        let carets = "^".repeat((span + missing).max(1));
        let tail = if self.label.is_empty() { carets } else { format!("{} {}", carets, self.label) };
        o += &format!("{} {} {}{}\n", pad, bar, lead, paint(YELLOW, &tail));
        if let Some(h) = &self.help {
            o += &format!("{} {}\n", pad, bar);
            o += &format!("{} = {}: {}\n", pad, paint(BOLD, "help"), h);
        }
        o
    }

    /// One JSON object with every field; `file` and `help` are null when `None`.
    pub fn json(&self) -> String {
        let opt = |v: &Option<String>| v.as_deref().map(json_str).unwrap_or_else(|| "null".to_string());
        format!(
            "{{\"severity\":{},\"message\":{},\"file\":{},\"line\":{},\"column\":{},\"end_column\":{},\"source_line\":{},\"label\":{},\"help\":{}}}",
            json_str(self.severity),
            json_str(&self.message),
            opt(&self.file),
            self.line,
            self.column,
            self.end_column,
            json_str(&self.source_line),
            json_str(&self.label),
            opt(&self.help)
        )
    }
}

/// The lines of a source, split like the lexer does (`\n`, `\r\n`, lone `\r`).
fn split_lines(t: &str) -> Vec<&str> {
    let t = t.strip_prefix('\u{feff}').unwrap_or(t);
    let b = t.as_bytes();
    let mut out = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < b.len() {
        if b[i] == b'\n' || b[i] == b'\r' {
            out.push(&t[start..i]);
            if b[i] == b'\r' && b.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
            start = i + 1;
        }
        i += 1;
    }
    out.push(&t[start..]);
    out
}

/// First place of `needle` in `hay` at or after `from`: a whole word when there is one, else any.
fn find(hay: &[char], needle: &[char], from: usize) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    let at = |i: usize| hay[i..i + needle.len()] == *needle;
    let edge = |c: Option<&char>, extra: &[char]| c.is_none_or(|c| c.is_whitespace() || extra.contains(c));
    let last = hay.len() - needle.len();
    let word = (from..=last).find(|&i| at(i) && edge(i.checked_sub(1).map(|j| &hay[j]), &['"', ';']) && edge(hay.get(i + needle.len()), &['"', ';', ',']));
    word.or_else(|| (from..=last).find(|&i| at(i)))
}

/// End (exclusive) of the statement that starts at `from`: the next `;` outside quotes
/// or the line end, without trailing spaces.
fn statement_end(chars: &[char], from: usize) -> usize {
    let (mut q, mut i) = (false, from);
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 1,
            '"' => q = !q,
            ';' if !q => break,
            _ => {}
        }
        i += 1;
    }
    let mut end = i.min(chars.len());
    while end > from + 1 && chars[end - 1].is_whitespace() {
        end -= 1;
    }
    end
}

fn one(w: &Warning, lines: Option<&Vec<&str>>) -> Diagnostic {
    let label = if w.label.is_empty() { "here".to_string() } else { w.label.clone() };
    let mut d = Diagnostic {
        severity: "warning",
        message: w.msg.clone(),
        file: w.file.clone(),
        line: w.line,
        column: 0,
        end_column: 0,
        source_line: String::new(),
        label,
        help: w.help.clone(),
    };
    if w.line == 0 {
        return d;
    }
    // a statement of exactly 80 chars ending in `...` may have been cut by `Warning::new`
    let full: Vec<char> = w.stmt.chars().collect();
    let cut = full.len() == 80 && w.stmt.ends_with("...");
    let head: &[char] = if cut { &full[..77] } else { &full };
    let Some(line) = lines.and_then(|l| l.get(w.line - 1)) else {
        d.source_line = w.stmt.clone();
        d.column = 1;
        let len = w.span.as_deref().map(|s| s.chars().count()).filter(|&n| n > 0).unwrap_or(head.len());
        d.end_column = 1 + len.max(1);
        return d;
    };
    // the lexer drops control characters (except tab); so do not let them reach a terminal
    let chars: Vec<char> = line.chars().filter(|c| !c.is_control() || *c == '\t').collect();
    d.source_line = chars.iter().collect();
    let first = chars.iter().position(|c| !c.is_whitespace()).unwrap_or(0);
    let (s, stmt_len) = if let Some(i) = find(&chars, &full, 0) {
        (i, full.len())
    } else if let Some(i) = cut.then(|| find(&chars, head, 0)).flatten() {
        // cut statement: it runs on to the next `;` outside quotes, or the line end
        (i, statement_end(&chars, i) - i)
    } else {
        (first, chars.len().saturating_sub(first))
    };
    let (start, len) = match w.span.as_deref().filter(|s| !s.is_empty()) {
        Some(sp) => {
            let sp: Vec<char> = sp.chars().collect();
            match find(&chars, &sp, s).or_else(|| find(&chars, &sp, 0)) {
                Some(i) => (i, sp.len()),
                None => (s, stmt_len),
            }
        }
        None => (s, stmt_len),
    };
    d.column = start + 1;
    d.end_column = start + len.max(1) + 1;
    d
}

/// One diagnostic per warning, in order. `sources` are the texts by file id (`None` = the top file).
pub fn diagnostics(warnings: &[Warning], sources: &[(Option<String>, String)]) -> Vec<Diagnostic> {
    let mut cache: Vec<Option<Vec<&str>>> = vec![None; sources.len()];
    warnings
        .iter()
        .map(|w| {
            let idx = if w.line == 0 { None } else { sources.iter().position(|(f, _)| *f == w.file) };
            if let Some(i) = idx {
                if cache[i].is_none() {
                    cache[i] = Some(split_lines(&sources[i].1));
                }
            }
            one(w, idx.and_then(|i| cache[i].as_ref()))
        })
        .collect()
}

/// The diagnostics as text, one blank line between them.
pub fn format_all(d: &[Diagnostic], color: bool) -> String {
    d.iter().map(|x| x.format(color)).collect::<Vec<_>>().join("\n")
}

fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.to_lowercase().chars().collect();
    let b: Vec<char> = b.to_lowercase().chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            cur.push((prev[j] + usize::from(ca != cb)).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// The closest known name, at most 2 edits away (and at most half as many edits as `name` has characters).
pub fn closest<'a>(name: &str, known: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let len = name.chars().count();
    known.into_iter().map(|k| (distance(name, k), k)).filter(|&(d, _)| d <= 2 && d * 2 <= len).min_by_key(|&(d, _)| d).map(|(_, k)| k)
}

/// `did you mean `button`?` for the closest known name, if there is one.
pub fn did_you_mean<'a>(name: &str, known: impl IntoIterator<Item = &'a str>) -> Option<String> {
    closest(name, known).map(|k| format!("did you mean `{}`?", k))
}
