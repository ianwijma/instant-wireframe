//! Parser. Port of `statements` and `parse` from explore/wf.js.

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
    "table", "side", "ico", "chart", "kbd", "nav", "tabs", "status",
];
/// Ops that take a point.
pub const POINT: &[&str] = &["t", "n", "h"];
const ALIAS: &[(&str, &str)] = &[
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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub op: String,
    pub nums: Vec<f64>,
    pub label: String,
    pub flags: Vec<String>,
    /// `.NUM` flag.
    pub num: Option<f64>,
    /// `.rN` flag.
    pub rad: Option<f64>,
    pub z: f64,
    /// Source order.
    pub n: usize,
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
    pub warnings: Vec<String>,
}

/// Splits on newlines and `;`, drops `#` comments, keeps quoted text intact.
pub fn statements(src: &str) -> Vec<String> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut q = false;
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            q = !q;
            cur.push(ch);
        } else if !q && ch == '#' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            // the newline itself ends the statement
            continue;
        } else if !q && (ch == '\n' || ch == ';') {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
        i += 1;
    }
    out.push(cur);
    out.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

/// `^\s*,?\s*(-?\d+(?:\.\d+)?)(?=[\s,]|$)`: returns the number and the rest.
fn take_num(s: &str) -> Option<(f64, &str)> {
    let b = s.as_bytes();
    let mut i = 0;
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
    i = skip_ws(s, i);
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
    let v: f64 = s[start..i].parse().ok()?;
    Some((v, &s[i..]))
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

/// `z12` -> 12 (prefix then only digits).
fn prefixed_num(f: &str, prefix: char) -> Option<f64> {
    let rest = f.strip_prefix(prefix)?;
    if all_digits(rest) {
        rest.parse().ok()
    } else {
        None
    }
}

pub fn parse(src: &str) -> Doc {
    let mut doc = Doc { w: 390.0, h: 844.0, gx: 0.0, gy: 0.0, style: None, items: vec![], warnings: vec![] };
    let mut z = 0.0;
    for st in statements(src) {
        let (op_raw, rest) = match st.find(char::is_whitespace) {
            Some(i) => (&st[..i], st[i..].trim_start()),
            None => (&st[..], ""),
        };
        let mut op = op_raw.to_lowercase();
        if let Some((_, to)) = ALIAS.iter().find(|(from, _)| *from == op) {
            op = to.to_string();
        }
        if let Some((a, b)) = op.split_once('x') {
            if all_digits(a) && all_digits(b) {
                doc.w = a.parse().unwrap_or(doc.w);
                doc.h = b.parse().unwrap_or(doc.h);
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
        } else if is_point || op == "g" || op == "s" {
            2
        } else if op == "dim" || op == "blur" || op == "z" {
            1
        } else {
            0
        };
        let mut nums: Vec<f64> = Vec::new();
        let mut r = rest;
        while nums.len() < want {
            match take_num(r) {
                Some((v, tail)) => {
                    nums.push(v);
                    r = tail;
                }
                None => break,
            }
        }
        if op == "s" {
            if nums.len() == 2 {
                doc.w = nums[0];
                doc.h = nums[1];
            }
            continue;
        }
        if op == "g" {
            if nums.len() == 2 {
                doc.gx = nums[0];
                doc.gy = nums[1];
            }
            continue;
        }
        if op == "z" {
            z = nums.first().copied().unwrap_or(0.0);
            if z.is_nan() {
                z = 0.0;
            }
            continue;
        }
        if op == "style" {
            doc.style = Some(rest.trim().to_string());
            continue;
        }
        if want == 4 && nums.len() != 4 {
            // all four or docked
            nums.clear();
            r = rest;
        } else if want == 2 && nums.len() != 2 && is_point {
            doc.warnings.push(format!("\"{}\": needs x y", st));
            continue;
        }
        if want == 0 && op != "dim" && op != "blur" {
            doc.warnings.push(format!("\"{}\": unknown command \"{}\"", st, op));
            continue;
        }
        // trailing .flags
        let mut flags: Vec<String> = Vec::new();
        let mut iz = z;
        let mut num = None;
        let mut rad = None;
        let mut words: Vec<&str> = r.split_whitespace().collect();
        while let Some(last) = words.last() {
            if !is_flag(last) {
                break;
            }
            let f = &last[1..];
            if let Some(v) = prefixed_num(f, 'z') {
                iz = v;
            } else if let Some(v) = prefixed_num(f, 'r') {
                rad = Some(v);
            } else if all_digits(f) {
                num = f.parse().ok();
            } else {
                flags.push(f.to_string());
            }
            words.pop();
        }
        let mut label = words.join(" ");
        if label.len() >= 2 && label.starts_with('"') && label.ends_with('"') {
            label = label[1..label.len() - 1].to_string();
        }
        let n = doc.items.len();
        doc.items.push(Item { op, nums, label, flags, num, rad, z: iz, n });
    }
    doc
}
