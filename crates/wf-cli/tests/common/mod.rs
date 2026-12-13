//! Shared by `golden.rs` and `coverage.rs`: paths, case discovery, manifests.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const LAYERS: [&str; 7] = ["a-rules", "b-styles", "c-pairs", "d-canvas", "e-screens", "f-cli", "g-check"];

/// Repo root (two levels above the wf-cli crate).
pub fn root() -> PathBuf {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    p.canonicalize().unwrap_or(p)
}

pub fn cases_dir() -> PathBuf {
    root().join("tests/cases")
}

pub fn expected_dir() -> PathBuf {
    root().join("tests/expected")
}

/// `<target>/`, derived from the integration-test scratch dir (`<target>/tmp`).
pub fn target_dir() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).parent().map(Path::to_path_buf).unwrap_or_else(|| root().join("target"))
}

/// One test case: an input file plus what the manifest says about it.
#[derive(Clone, Debug)]
pub struct Case {
    pub layer: String,
    /// `<section>/<name>`
    pub key: String,
    pub section: String,
    pub name: String,
    /// Path relative to `tests/cases/<layer>/` (`<section>/<name>.wf`).
    pub rel: String,
    pub styles: Vec<String>,
    pub svg: bool,
    pub png: bool,
    /// Some(list): the png is made only for these styles (default: all of `styles`).
    pub png_styles: Option<Vec<String>>,
    pub scale: Option<f64>,
    pub args: Vec<String>,
    pub exit: i32,
    pub text: bool,
    pub stdin: bool,
    /// false: the runner passes no `-s` (so the file's own `style` statement decides).
    pub style_flag: bool,
    /// Some(text): the run gets this `config.yaml` and the runner does not pass `--no-config`
    /// (a case can still pass it itself in `args`).
    pub config: Option<String>,
    /// Some(substring): the `.txt` keeps only the lines of stderr/stdout that contain it
    /// (for reports too long to store).
    pub text_filter: Option<String>,
    /// Some(name): the image is written to `{tmp}/<name>` (or to stdout for "-") instead of
    /// `out.<ext>`, and that is what gets compared (for `-o x.jpg`, `-o x.SVG`, `-o -`).
    pub out_file: Option<String>,
    pub known_failure: Option<String>,
}

impl Case {
    pub fn wf_path(&self) -> PathBuf {
        cases_dir().join(&self.layer).join(&self.rel)
    }
    pub fn id(&self) -> String {
        format!("{}/{}", self.layer, self.key)
    }
    /// Expected file for `(style, ext)`; style `None` = the text file.
    pub fn expected(&self, style: Option<&str>, ext: &str) -> PathBuf {
        let base = expected_dir().join(&self.layer).join(&self.section);
        match style {
            Some(s) => base.join(format!("{}.{}.{}", self.name, s, ext)),
            None => base.join(format!("{}.{}", self.name, ext)),
        }
    }
    /// Is the png made for this style?
    pub fn png_for(&self, style: &str) -> bool {
        self.png_styles.as_ref().map_or(true, |l| l.iter().any(|x| x == style))
    }
    /// Every expected file this case owns (also for known failures).
    pub fn owned(&self) -> Vec<PathBuf> {
        let mut v = Vec::new();
        for s in &self.styles {
            if self.svg {
                v.push(self.expected(Some(s), "svg"));
            }
            if self.png && self.png_for(s) {
                v.push(self.expected(Some(s), "png"));
            }
        }
        if self.text {
            v.push(self.expected(None, "txt"));
        }
        v
    }
}

pub fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = fs::read_dir(dir) {
        let mut es: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        es.sort();
        for p in es {
            if p.is_dir() {
                walk(&p, out);
            } else {
                out.push(p);
            }
        }
    }
}

fn read_manifest(path: &Path, into: &mut BTreeMap<String, toml::Table>, errs: &mut Vec<String>) {
    let Ok(text) = fs::read_to_string(path) else { return };
    let table = match text.parse::<toml::Table>() {
        Ok(t) => t,
        Err(e) => {
            errs.push(format!("{}: {}", path.display(), e.message()));
            return;
        }
    };
    for (k, v) in table {
        match v {
            toml::Value::Table(t) => {
                if into.insert(k.clone(), t).is_some() {
                    errs.push(format!("{}: duplicate entry \"{}\"", path.display(), k));
                }
            }
            _ => errs.push(format!("{}: \"{}\" is not a table", path.display(), k)),
        }
    }
}

fn strings(v: &toml::Value, what: &str, errs: &mut Vec<String>) -> Vec<String> {
    match v.as_array() {
        Some(a) => a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
        None => {
            errs.push(format!("{}: expected a list of strings", what));
            vec![]
        }
    }
}

/// Finds every case (all `.wf` files) and applies the manifests.
/// Errors (bad manifest, entry without input, bad key) are returned as text.
pub fn load_cases() -> (Vec<Case>, Vec<String>) {
    let styles_all: Vec<String> = wf_core::style_names().iter().map(|s| s.to_string()).collect();
    let mut cases = Vec::new();
    let mut errs = Vec::new();
    for layer in LAYERS {
        let ldir = cases_dir().join(layer);
        let mut manifest = BTreeMap::new();
        for f in ["cases.toml", "cases.gen.toml"] {
            read_manifest(&ldir.join(f), &mut manifest, &mut errs);
        }
        let mut files = Vec::new();
        walk(&ldir, &mut files);
        let mut seen = std::collections::BTreeSet::new();
        for p in files {
            if p.extension().and_then(|e| e.to_str()) != Some("wf") {
                continue;
            }
            // `<name>.part.wf` is a fixture included by a case with `use`, not a case itself
            if p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with(".part.wf")) {
                continue;
            }
            let rel = p.strip_prefix(&ldir).unwrap().to_string_lossy().replace('\\', "/");
            let parts: Vec<&str> = rel.trim_end_matches(".wf").split('/').collect();
            if parts.len() != 2 {
                errs.push(format!("{}/{}: a case is <section>/<name>.wf", layer, rel));
                continue;
            }
            let (section, name) = (parts[0].to_string(), parts[1].to_string());
            let key = format!("{}/{}", section, name);
            seen.insert(key.clone());
            let empty = toml::Table::new();
            let m = manifest.get(&key).unwrap_or(&empty);
            let mut c = Case {
                layer: layer.to_string(),
                key: key.clone(),
                section,
                name,
                rel,
                styles: vec!["clean".to_string()],
                svg: true,
                png: false,
                png_styles: None,
                scale: None,
                args: vec![],
                exit: 0,
                text: false,
                stdin: false,
                style_flag: true,
                config: None,
                text_filter: None,
                out_file: None,
                known_failure: None,
            };
            let at = format!("{}/{}", layer, key);
            for (k, v) in m {
                match (k.as_str(), v) {
                    ("styles", toml::Value::String(s)) if s == "all" => c.styles = styles_all.clone(),
                    ("styles", toml::Value::String(s)) => errs.push(format!("{}: styles = \"{}\" (use \"all\" or a list)", at, s)),
                    ("styles", v) => c.styles = strings(v, &at, &mut errs),
                    ("svg", toml::Value::Boolean(b)) => c.svg = *b,
                    ("png", toml::Value::Boolean(b)) => c.png = *b,
                    ("png_styles", v) => c.png_styles = Some(strings(v, &at, &mut errs)),
                    ("text", toml::Value::Boolean(b)) => c.text = *b,
                    ("stdin", toml::Value::Boolean(b)) => c.stdin = *b,
                    ("style_flag", toml::Value::Boolean(b)) => c.style_flag = *b,
                    ("scale", toml::Value::Float(f)) => c.scale = Some(*f),
                    ("scale", toml::Value::Integer(i)) => c.scale = Some(*i as f64),
                    ("exit", toml::Value::Integer(i)) => c.exit = *i as i32,
                    ("args", v) => c.args = strings(v, &at, &mut errs),
                    ("config", toml::Value::String(s)) => c.config = Some(s.clone()),
                    ("text_filter", toml::Value::String(s)) => c.text_filter = Some(s.clone()),
                    ("out_file", toml::Value::String(s)) => c.out_file = Some(s.clone()),
                    ("known_failure", toml::Value::String(s)) => c.known_failure = Some(s.clone()),
                    _ => errs.push(format!("{}: bad key or value type: {}", at, k)),
                }
            }
            for s in &c.styles {
                if !styles_all.contains(s) {
                    errs.push(format!("{}: unknown style \"{}\"", at, s));
                }
            }
            cases.push(c);
        }
        for k in manifest.keys() {
            if !seen.contains(k) {
                errs.push(format!("{}/cases: entry \"{}\" has no .wf input", layer, k));
            }
        }
    }
    (cases, errs)
}
