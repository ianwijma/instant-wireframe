//! Coverage of the golden suite: fails while anything below has no case.
//!
//!   cargo test -j 4 -p wf-cli --test coverage -- --nocapture
//!
//! Lists, and where they come from:
//!   commands (a)  wf_core::commands()    (BOX, POINT, CONTROL tables: the parser's own);
//!                 each needs a case in a-rules `s9-*`
//!   commands (b)  same list; each needs a case in b-styles
//!   aliases       wf_core::ALIAS         each alias written in some case input
//!   presets       wf_core::PRESETS       each preset word used as a statement
//!   flags         wf_core::flags_for(cmd) per command: (command, flag) used in some input
//!   warnings      warning message literals found in crates/*/src (`warn(`, `Warning::new(`,
//!                 and the `clamp`/`clamp_grid` "what" names), each matched in an expected .txt
//!   limits        `const` in limits.rs, `MAX_*` in check.rs, MAX_SHEET_TILES in render.rs;
//!                 entries in tests/coverage.toml [limits], with existing case names
//!   cli options   lines of `wf -h`; each in some case's `args` (-f -s -o: implicit in every case)
//!   check kinds   `Kind` arms in check.rs; each name appears in a g-check expected .txt
//!   spec sections numbered `##`/`###` headings of docs/wf-language.md: a case dir `s<num>-*`
//!                 (or `s<num>.*`), or an entry in coverage.toml [spec_exempt]
//! Items can be waived in tests/coverage.toml `[exempt.<kind>]` ("item key" = "reason").
//! The full list is written to target/coverage-report.txt.

mod common;

use common::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default()
}

fn rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let mut all = Vec::new();
    walk(dir, &mut all);
    out.extend(all.into_iter().filter(|p| p.extension().and_then(|e| e.to_str()) == Some("rs")));
}

/// Source text without comment lines and without the `#[cfg(test)]` tail.
fn code_only(src: &str) -> String {
    let cut = src.find("#[cfg(test)]").unwrap_or(src.len());
    src[..cut].lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n")
}

/// Arguments text of every call `name(...)` (not a `fn` definition, not a method call).
fn calls(src: &str, name: &str) -> Vec<String> {
    let b: Vec<char> = src.chars().collect();
    let pat: Vec<char> = format!("{}(", name).chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + pat.len() <= b.len() {
        if b[i..i + pat.len()] == pat[..] {
            let before: String = b[..i].iter().rev().take(4).collect::<String>().chars().rev().collect();
            let prev = b.get(i.wrapping_sub(1)).copied().unwrap_or(' ');
            let ident = prev.is_alphanumeric() || prev == '_' || prev == '.';
            if !ident && !before.ends_with("fn ") {
                let mut depth = 0;
                let mut j = i + pat.len() - 1;
                let start = j + 1;
                let mut in_str = false;
                while j < b.len() {
                    let c = b[j];
                    if in_str {
                        if c == '\\' {
                            j += 1;
                        } else if c == '"' {
                            in_str = false;
                        }
                    } else if c == '"' {
                        in_str = true;
                    } else if c == '\'' && b.get(j + 1) == Some(&'\\') {
                        j += 3;
                    } else if c == '\'' && b.get(j + 2) == Some(&'\'') {
                        j += 2;
                    } else if c == '(' {
                        depth += 1;
                    } else if c == ')' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    j += 1;
                }
                out.push(b[start..j.min(b.len())].iter().collect());
            }
            i += pat.len();
        } else {
            i += 1;
        }
    }
    out
}

/// The first non-empty string literal of `s`.
fn first_literal(s: &str) -> Option<String> {
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < b.len() {
        if b[i] == '"' {
            let mut lit = String::new();
            i += 1;
            while i < b.len() && b[i] != '"' {
                if b[i] == '\\' && i + 1 < b.len() {
                    i += 1;
                    lit.push(if b[i] == 'n' { '\n' } else { b[i] });
                } else {
                    lit.push(b[i]);
                }
                i += 1;
            }
            if !lit.is_empty() {
                return Some(lit);
            }
        }
        i += 1;
    }
    None
}

/// Format string -> literal pieces between `{...}` placeholders.
fn pieces(fmt: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let b: Vec<char> = fmt.chars().collect();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            '{' if b.get(i + 1) == Some(&'{') => {
                out.last_mut().unwrap().push('{');
                i += 1;
            }
            '}' if b.get(i + 1) == Some(&'}') => {
                out.last_mut().unwrap().push('}');
                i += 1;
            }
            '{' => {
                while i < b.len() && b[i] != '}' {
                    i += 1;
                }
                out.push(String::new());
            }
            c => out.last_mut().unwrap().push(c),
        }
        i += 1;
    }
    out.into_iter().filter(|p| !p.is_empty()).collect()
}

fn line_matches(line: &str, pcs: &[String]) -> bool {
    let mut at = 0;
    for p in pcs {
        match line[at..].find(p.as_str()) {
            Some(k) => at += k + p.len(),
            None => return false,
        }
    }
    true
}

fn flag_word(w: &str) -> Option<String> {
    let b = w.as_bytes();
    if b.len() < 2 || b[0] != b'.' {
        return None;
    }
    let mut i = 1;
    while i < b.len() && b[i].is_ascii_lowercase() {
        i += 1;
    }
    let letters = i - 1;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i != b.len() {
        return None;
    }
    let f = &w[1..];
    let digits = &f[letters..];
    Some(if letters == 0 {
        ".N".to_string()
    } else if letters == 1 && !digits.is_empty() && matches!(&f[..1], "z" | "r" | "p" | "n") {
        format!(".{}N", &f[..1])
    } else {
        w.to_string()
    })
}

struct Input {
    layer: String,
    section: String,
    /// (canonical op, first word as written, flags used)
    stmts: Vec<(String, String, Vec<String>)>,
}

fn load_inputs(cases: &[Case]) -> Vec<Input> {
    cases
        .iter()
        .map(|c| {
            let src = String::from_utf8_lossy(&fs::read(c.wf_path()).unwrap_or_default()).into_owned();
            let stmts = wf_core::statements(&src)
                .into_iter()
                .map(|(_, st)| {
                    let mut words = st.split_whitespace();
                    let first = words.next().unwrap_or("").to_string();
                    let low = first.to_ascii_lowercase();
                    let op = wf_core::ALIAS.iter().find(|(a, _)| *a == low).map(|(_, t)| t.to_string()).unwrap_or(low);
                    let rest: Vec<&str> = words.collect();
                    let flags: Vec<String> = rest.iter().rev().map_while(|w| flag_word(w)).collect();
                    (op, first, flags)
                })
                .collect();
            Input { layer: c.layer.clone(), section: c.section.clone(), stmts }
        })
        .collect()
}

#[derive(Default)]
struct Report {
    total: BTreeMap<&'static str, usize>,
    missing: BTreeMap<&'static str, Vec<String>>,
    exempt: BTreeMap<String, BTreeSet<String>>,
}

impl Report {
    fn check(&mut self, kind: &'static str, item: String, covered: bool) {
        *self.total.entry(kind).or_default() += 1;
        let waived = self.exempt.get(kind).is_some_and(|s| s.contains(&item));
        if !covered && !waived {
            self.missing.entry(kind).or_default().push(item);
        }
    }
}

#[test]
fn coverage() {
    let (cases, errs) = load_cases();
    assert!(errs.is_empty(), "manifest errors:\n{}", errs.join("\n"));
    let inputs = load_inputs(&cases);
    let cfg: toml::Table = read(&root().join("tests/coverage.toml")).parse().unwrap_or_default();
    let mut rep = Report::default();
    if let Some(toml::Value::Table(ex)) = cfg.get("exempt") {
        for (kind, v) in ex {
            if let toml::Value::Table(items) = v {
                rep.exempt.insert(kind.clone(), items.keys().cloned().collect());
            }
        }
    }

    // commands, aliases, presets, flags
    let used_ops = |f: &dyn Fn(&Input) -> bool| -> BTreeSet<String> {
        inputs.iter().filter(|i| f(i)).flat_map(|i| i.stmts.iter().map(|s| s.0.clone())).collect()
    };
    let in_a = used_ops(&|i| i.layer == "a-rules" && i.section.starts_with("s9-"));
    let in_b = used_ops(&|i| i.layer == "b-styles");
    let written: BTreeSet<String> = inputs.iter().flat_map(|i| i.stmts.iter().map(|s| s.1.to_ascii_lowercase())).collect();
    let pairs: BTreeSet<(String, String)> =
        inputs.iter().flat_map(|i| i.stmts.iter().flat_map(|s| s.2.iter().map(|f| (s.0.clone(), f.clone())))).collect();
    for (name, aliases) in wf_core::commands() {
        rep.check("commands-a", name.to_string(), in_a.contains(name));
        rep.check("commands-b", name.to_string(), in_b.contains(name));
        for a in aliases {
            rep.check("aliases", format!("{} (= {})", a, name), written.contains(a));
        }
        for f in wf_core::flags_for(name) {
            rep.check("flags", format!("{} {}", name, f), pairs.contains(&(name.to_string(), f.clone())));
        }
    }
    for (p, _, _) in wf_core::PRESETS {
        rep.check("presets", p.to_string(), written.contains(*p));
    }

    // warnings
    let mut srcs = Vec::new();
    rs_files(&root().join("crates/wf-core/src"), &mut srcs);
    rs_files(&root().join("crates/wf-cli/src"), &mut srcs);
    let mut pats: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for f in &srcs {
        let code = code_only(&read(f));
        for name in ["warn", "Warning::new"] {
            for args in calls(&code, name) {
                if let Some(lit) = first_literal(&args) {
                    let pcs = pieces(&lit);
                    if lit.starts_with("{}") || pcs.is_empty() {
                        continue; // generic helper format, covered through the `what` names below
                    }
                    pats.insert(pcs.iter().map(|p| format!("{}\u{2026}", p)).collect::<String>().trim_end_matches('\u{2026}').to_string(), pcs);
                }
            }
        }
        for name in ["clamp", "clamp_grid", "changed"] {
            for args in calls(&code, name) {
                if let Some(what) = first_literal(&args) {
                    let p = format!("{}: you entered ", what);
                    pats.insert(p.clone(), vec![p]);
                }
            }
        }
    }
    let mut txts = Vec::new();
    walk(&expected_dir(), &mut txts);
    let lines: Vec<(String, String)> = txts
        .iter()
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("txt"))
        .flat_map(|p| {
            let layer = p.strip_prefix(expected_dir()).unwrap().components().next().unwrap().as_os_str().to_string_lossy().into_owned();
            read(p).lines().map(|l| (layer.clone(), l.to_string())).collect::<Vec<_>>()
        })
        .collect();
    for (key, pcs) in &pats {
        rep.check("warnings", key.clone(), lines.iter().any(|(_, l)| line_matches(l, pcs)));
    }

    // limits
    let mut consts: Vec<String> = Vec::new();
    for l in read(&root().join("crates/wf-core/src/limits.rs")).lines() {
        if let Some(r) = l.strip_prefix("pub const ") {
            consts.push(r.split(':').next().unwrap_or("").to_string());
        }
    }
    for (file, only) in [("check.rs", "MAX_"), ("render.rs", "MAX_SHEET_TILES")] {
        for l in read(&root().join("crates/wf-core/src").join(file)).lines() {
            let l = l.trim_start().trim_start_matches("pub ");
            if let Some(r) = l.strip_prefix("const ") {
                let n = r.split(':').next().unwrap_or("").to_string();
                if n.starts_with(only) {
                    consts.push(n);
                }
            }
        }
    }
    let known_cases: BTreeSet<String> = cases.iter().map(|c| c.id()).collect();
    let lim = cfg.get("limits").and_then(|v| v.as_table()).cloned().unwrap_or_default();
    for n in &consts {
        let listed: Vec<String> = lim.get(n).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        let bad: Vec<&String> = listed.iter().filter(|c| !known_cases.contains(*c)).collect();
        let item = if bad.is_empty() { n.clone() } else { format!("{} (unknown case {})", n, bad[0]) };
        rep.check("limits", item, !listed.is_empty() && bad.is_empty());
    }
    for n in lim.keys() {
        rep.check("limits", format!("{} (in coverage.toml, not in the code)", n), consts.contains(n));
    }

    // cli options
    let help = std::process::Command::new(env!("CARGO_BIN_EXE_wf")).arg("-h").output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let used_args: BTreeSet<&str> = cases.iter().flat_map(|c| c.args.iter().map(String::as_str)).collect();
    for l in help.lines().filter(|l| l.starts_with("  -")) {
        let head = l[2..].split("  ").next().unwrap_or("");
        let names: Vec<&str> = head.split(|c: char| c == ',' || c.is_whitespace()).filter(|w| w.starts_with('-')).collect();
        let implicit = names.iter().any(|n| matches!(*n, "-f" | "-s" | "-o"));
        rep.check("cli-options", head.trim().to_string(), (implicit && !cases.is_empty()) || names.iter().any(|n| used_args.contains(n)));
    }

    // check finding kinds
    let check_rs = read(&root().join("crates/wf-core/src/check.rs"));
    let g_text: String = txts
        .iter()
        .filter(|p| p.starts_with(expected_dir().join("g-check")) && p.extension().and_then(|e| e.to_str()) == Some("txt"))
        .map(|p| read(p))
        .collect();
    for l in check_rs.lines() {
        if let Some(r) = l.trim().strip_prefix("Kind::") {
            if let Some((variant, rest)) = r.split_once(" => \"") {
                let name = rest.split('"').next().unwrap_or("");
                rep.check("check-kinds", format!("{} ({})", variant, name), g_text.contains(&format!(" {}: ", name)) || g_text.contains(&format!("\"kind\":\"{}\"", name)));
            }
        }
    }

    // spec sections
    let dirs: Vec<String> = LAYERS
        .iter()
        .flat_map(|l| fs::read_dir(cases_dir().join(l)).into_iter().flatten().flatten())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let spec_exempt: BTreeSet<String> = cfg.get("spec_exempt").and_then(|v| v.as_table()).map(|t| t.keys().cloned().collect()).unwrap_or_default();
    for l in read(&root().join("docs/wf-language.md")).lines() {
        let Some(h) = l.strip_prefix("### ").or_else(|| l.strip_prefix("## ")) else { continue };
        let num = h.split_whitespace().next().unwrap_or("").trim_end_matches('.');
        if num.is_empty() || !num.chars().all(|c| c.is_ascii_digit() || c == '.') {
            continue;
        }
        let covered = dirs.iter().any(|d| d.starts_with(&format!("s{}-", num)) || d.starts_with(&format!("s{}.", num)));
        rep.check("spec-sections", format!("{} {}", num, h.trim_start_matches(num).trim_start_matches('.').trim()), covered || spec_exempt.contains(num));
    }

    // report
    let total_missing: usize = rep.missing.values().map(Vec::len).sum();
    let total: usize = rep.total.values().sum();
    let mut full = String::new();
    let mut short = format!("coverage: {} of {} items have no case\n", total_missing, total);
    for (kind, t) in &rep.total {
        let m = rep.missing.get(kind).cloned().unwrap_or_default();
        full += &format!("== {}: {} uncovered of {}\n", kind, m.len(), t);
        for i in &m {
            full += &format!("  {}\n", i);
        }
        if m.is_empty() {
            short += &format!("  {:<28} ok ({})\n", kind, t);
        } else {
            let shown: Vec<&str> = m.iter().take(12).map(String::as_str).collect();
            let more = if m.len() > 12 { format!(" ... +{}", m.len() - 12) } else { String::new() };
            short += &format!("  {:<28} {}/{} uncovered: {}{}\n", kind, m.len(), t, shown.join(", "), more);
        }
    }
    let path = target_dir().join("coverage-report.txt");
    let _ = fs::write(&path, &full);
    short += &format!("full list: {}\n", path.display());
    println!("{}", short);
    assert!(total_missing == 0, "{}", short);
}
