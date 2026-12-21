//! Generates the table-driven inputs and manifests of the golden test suite.
//!
//! Output (paths relative to the repo root):
//! - `tests/cases/{b-styles,c-pairs,d-canvas}/**.wf` and `cases.toml` of those layers
//! - `tests/cases/a-rules/s6.1-bytes/*.wf` and `tests/cases/a-rules/cases.gen.toml`
//! - `tests/cases/f-cli/s11.4-limits-gen/*.wf`, `tests/cases/g-check/s12.2-check-caps/*.wf`
//!   and `cases.gen.toml` of those two layers (long inputs for the statement and check caps)
//!
//! Those paths are owned by the generator: `write` replaces them, `check` reports
//! every difference (missing, changed, extra).

pub mod tables;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use tables::*;

pub const COLORS: [&str; 5] = ["red", "green", "blue", "orange", "gray"];

/// Directories (relative to the root) that hold only generated files.
pub const OWNED_DIRS: &[&str] = &[
    "tests/cases/b-styles",
    "tests/cases/c-pairs",
    "tests/cases/d-canvas",
    "tests/cases/a-rules/s6.1-bytes",
    "tests/cases/f-cli/s11.4-limits-gen",
    "tests/cases/g-check/s12.2-check-caps",
];

#[derive(Default)]
struct Entry {
    key: String,
    all_styles: bool,
    svg: bool,
    png: bool,
    scale: Option<&'static str>,
    exit: i32,
    text: bool,
    args: &'static [&'static str],
    text_filter: Option<&'static str>,
}

impl Entry {
    fn new(section: &str, name: &str) -> Entry {
        Entry { key: format!("{}/{}", section, name), svg: true, ..Entry::default() }
    }
    fn render(&self) -> String {
        let mut s = format!("[\"{}\"]\n", self.key);
        if self.all_styles {
            s += "styles = \"all\"\n";
        }
        if !self.svg {
            s += "svg = false\n";
        }
        if self.png {
            s += "png = true\n";
        }
        if let Some(sc) = self.scale {
            s += &format!("scale = {}\n", sc);
        }
        if self.exit != 0 {
            s += &format!("exit = {}\n", self.exit);
        }
        if self.text {
            s += "text = true\n";
        }
        if !self.args.is_empty() {
            let list: Vec<String> = self.args.iter().map(|a| format!("\"{}\"", a)).collect();
            s += &format!("args = [{}]\n", list.join(", "));
        }
        if let Some(f) = self.text_filter {
            s += &format!("text_filter = \"{}\"\n", f);
        }
        s
    }
}

/// Greedy pairwise cover: rows of value indexes so that every pair of values of
/// every two factors appears in at least one row. Deterministic.
pub fn pairwise(levels: &[usize]) -> Vec<Vec<usize>> {
    let k = levels.len();
    if k == 0 {
        return vec![vec![]];
    }
    if k == 1 {
        return (0..levels[0]).map(|v| vec![v]).collect();
    }
    let mut uncovered: BTreeSet<(usize, usize, usize, usize)> = BTreeSet::new();
    for i in 0..k {
        for j in i + 1..k {
            for a in 0..levels[i] {
                for b in 0..levels[j] {
                    uncovered.insert((i, a, j, b));
                }
            }
        }
    }
    let pair = |f: usize, v: usize, g: usize, w: usize| if f < g { (f, v, g, w) } else { (g, w, f, v) };
    let mut rows = Vec::new();
    while let Some(&(i, a, j, b)) = uncovered.iter().next() {
        let mut row: Vec<Option<usize>> = vec![None; k];
        row[i] = Some(a);
        row[j] = Some(b);
        for f in 0..k {
            if row[f].is_some() {
                continue;
            }
            let mut best = (0usize, 0usize);
            for v in 0..levels[f] {
                let gain = (0..k).filter_map(|g| row[g].map(|w| (g, w))).filter(|&(g, w)| uncovered.contains(&pair(f, v, g, w))).count();
                if gain > best.0 {
                    best = (gain, v);
                }
            }
            row[f] = Some(best.1);
        }
        let row: Vec<usize> = row.into_iter().map(|v| v.unwrap_or(0)).collect();
        for x in 0..k {
            for y in x + 1..k {
                uncovered.remove(&(x, row[x], y, row[y]));
            }
        }
        rows.push(row);
    }
    rows
}

fn add(files: &mut BTreeMap<String, Vec<u8>>, layer: &str, section: &str, name: &str, src: &[u8]) {
    files.insert(format!("tests/cases/{}/{}/{}.wf", layer, section, name), src.to_vec());
}

/// All generated files: path relative to the root -> bytes.
pub fn generate() -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let (mut a, mut b, mut c, mut d): (Vec<Entry>, Vec<Entry>, Vec<Entry>, Vec<Entry>) = Default::default();

    for r in A_BYTES {
        add(&mut files, "a-rules", "s6.1-bytes", r.name, r.bytes);
        let mut e = Entry::new("s6.1-bytes", r.name);
        e.exit = r.exit;
        e.text = r.exit != 0 || r.text;
        e.svg = r.exit == 0;
        a.push(e);
    }

    for r in B_COMMANDS {
        add(&mut files, "b-styles", r.section, r.name, r.src.as_bytes());
        let mut e = Entry::new(r.section, r.name);
        e.all_styles = true;
        b.push(e);
    }
    for r in B_SHEETS {
        add(&mut files, "b-styles", r.section, &format!("sheet-{}", r.name), r.src.as_bytes());
        let mut e = Entry::new(r.section, &format!("sheet-{}", r.name));
        e.all_styles = true;
        e.png = true;
        e.scale = Some(r.scale);
        b.push(e);
    }

    for r in C_PAIRS {
        let levels: Vec<usize> = r.factors.iter().map(|f| f.len()).collect();
        for (n, row) in pairwise(&levels).iter().enumerate() {
            let mut src = format!("phone\n{}", r.head);
            if !r.label.is_empty() {
                src += " ";
                src += r.label;
            }
            for (f, &v) in row.iter().enumerate() {
                if !r.factors[f][v].is_empty() {
                    src += " ";
                    src += r.factors[f][v];
                }
            }
            src += "\n";
            let name = format!("{}-{:02}", r.name, n + 1);
            add(&mut files, "c-pairs", r.section, &name, src.as_bytes());
            let mut e = Entry::new(r.section, &name);
            e.png = r.png && n == 0;
            e.scale = if e.png { Some("0.7") } else { None };
            c.push(e);
        }
    }
    for r in C_COLOR_ONLY {
        let mut src = String::from("phone\n");
        for (i, col) in COLORS.iter().enumerate() {
            let y = 10 + i * r.step;
            let line = r.tpl.replace("{c}", col).replace("{y2}", &(y + r.step - 10).to_string()).replace("{y}", &y.to_string());
            src += &line;
            src += "\n";
        }
        let name = format!("{}-colors", r.name);
        add(&mut files, "c-pairs", r.section, &name, src.as_bytes());
        c.push(Entry::new(r.section, &name));
    }
    for r in C_COLORS {
        for col in COLORS {
            let name = format!("{}-{}", r.name, col);
            add(&mut files, "c-pairs", r.section, &name, r.src.replace("{c}", col).as_bytes());
            let mut e = Entry::new(r.section, &name);
            e.all_styles = true;
            e.png = r.png_colors.contains(&col);
            e.scale = if e.png { Some(r.scale) } else { None };
            c.push(e);
        }
    }

    for r in D_CANVAS {
        add(&mut files, "d-canvas", r.section, r.name, r.src.as_bytes());
        let mut e = Entry::new(r.section, r.name);
        e.all_styles = r.all;
        e.png = r.scale.is_some();
        e.scale = r.scale;
        d.push(e);
    }

    // Inputs that only need many lines (limits of the statement count and of check mode).
    let (mut f, mut g): (Vec<Entry>, Vec<Entry>) = Default::default();
    {
        // 10,001 statements: one over MAX_STATEMENTS (they draw nothing)
        let src = "z 1\n".repeat(10_001);
        add(&mut files, "f-cli", "s11.4-limits-gen", "statements-over", src.as_bytes());
        let mut e = Entry::new("s11.4-limits-gen", "statements-over");
        e.svg = false;
        e.text = true;
        f.push(e);

        // 64 boxes that overlap each other partly: 2,016 pairs, over MAX_FINDINGS (2,000)
        let mut src = String::from("s 300 300\n");
        for i in 0..64 {
            src += &format!("b {} {} {} {}\n", i, i, i + 100, i + 100);
        }
        add(&mut files, "g-check", "s12.2-check-caps", "findings-over", src.as_bytes());
        let mut e = Entry::new("s12.2-check-caps", "findings-over");
        e.svg = false;
        e.text = true;
        e.exit = 4;
        e.args = &["validate"];
        e.text_filter = Some("check:");
        g.push(e);

        // 127 nested boxes: 8,001 overlapping pairs (over MAX_PAIRS = 8,000), no finding at all
        let mut src = String::from("s 300 300\n");
        for i in 0..127 {
            src += &format!("b {} {} {} {}\n", i, i, 299 - i, 299 - i);
        }
        add(&mut files, "g-check", "s12.2-check-caps", "pairs-over", src.as_bytes());
        let mut e = Entry::new("s12.2-check-caps", "pairs-over");
        e.svg = false;
        e.text = true;
        e.exit = 3;
        e.args = &["validate"];
        g.push(e);
    }

    for (layer, file, entries) in [
        ("f-cli", "cases.gen.toml", f),
        ("g-check", "cases.gen.toml", g),
        ("a-rules", "cases.gen.toml", a),
        ("b-styles", "cases.toml", b),
        ("c-pairs", "cases.toml", c),
        ("d-canvas", "cases.toml", d),
    ] {
        let mut text = String::from("# Generated by `cargo run -p wf-testgen`. Do not edit.\n");
        for e in &entries {
            let body = e.render();
            // an entry with no keys is all defaults: the manifest lists only differences
            if body.lines().count() > 1 {
                text += "\n";
                text += &body;
            }
        }
        files.insert(format!("tests/cases/{}/{}", layer, file), text.into_bytes());
    }
    files
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else {
                out.push(p);
            }
        }
    }
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// Differences between the generated set and the tree. Empty = up to date.
pub fn check(root: &Path) -> Vec<String> {
    let files = generate();
    let mut diffs = Vec::new();
    for (path, bytes) in &files {
        match fs::read(root.join(path)) {
            Ok(have) if &have == bytes => {}
            Ok(_) => diffs.push(format!("changed: {}", path)),
            Err(_) => diffs.push(format!("missing: {}", path)),
        }
    }
    for dir in OWNED_DIRS {
        let mut found = Vec::new();
        walk(&root.join(dir), &mut found);
        for p in found {
            let r = rel(root, &p);
            if !files.contains_key(&r) {
                diffs.push(format!("extra: {}", r));
            }
        }
    }
    diffs
}

/// Writes the generated files and removes stale ones in the owned dirs.
pub fn write(root: &Path) -> std::io::Result<usize> {
    let files = generate();
    for dir in OWNED_DIRS {
        let mut found = Vec::new();
        walk(&root.join(dir), &mut found);
        for p in found {
            if !files.contains_key(&rel(root, &p)) {
                fs::remove_file(p)?;
            }
        }
    }
    for (path, bytes) in &files {
        let full = root.join(path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent)?;
        }
        if fs::read(&full).ok().as_ref() != Some(bytes) {
            fs::write(full, bytes)?;
        }
    }
    Ok(files.len())
}

/// The repo root (two levels above this crate).
pub fn default_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
