//! `use FILE`: includes through a resolver (the core does no IO).

use std::collections::HashMap;
use wf_core::{check, parse, parse_with, render_auto_with, Resolve};

/// Files in memory; ids are the paths as written (joined onto the includer's directory).
struct Mem(HashMap<&'static str, &'static str>);

impl Mem {
    fn new(files: &[(&'static str, &'static str)]) -> Mem {
        Mem(files.iter().copied().collect())
    }
}

impl Resolve for Mem {
    fn read(&self, path: &str, from: Option<&str>) -> Result<(String, String), String> {
        let dir = from.and_then(|f| f.rfind('/').map(|i| &f[..=i])).unwrap_or("");
        let id = format!("{}{}", dir, path);
        match self.0.get(id.as_str()) {
            Some(s) => Ok((id, s.to_string())),
            None => Err("no such file or directory".to_string()),
        }
    }
}

fn msgs(d: &wf_core::Doc) -> Vec<String> {
    d.warnings.iter().map(|w| w.to_string()).collect()
}

#[test]
fn splices_statements_in_place() {
    let m = Mem::new(&[("a.wf", "t 2 2 two; t 3 3 three")]);
    let d = parse_with("t 1 1 one\nuse a.wf\nt 4 4 four", Some("main.wf"), &m);
    let labels: Vec<&str> = d.items.iter().map(|i| i.label.as_str()).collect();
    assert_eq!(labels, ["one", "two", "three", "four"]);
    assert!(d.warnings.is_empty());
    assert_eq!(d.items[1].file.as_deref(), Some("a.wf"));
    assert_eq!(d.items[1].line, 1);
    assert_eq!(d.items[0].file, None);
    assert_eq!(d.items.iter().map(|i| i.n).collect::<Vec<_>>(), [0, 1, 2, 3]);
}

#[test]
fn quoted_path_and_nested_relative_to_includer() {
    let m = Mem::new(&[("parts/my file.wf", "use inner.wf"), ("parts/inner.wf", "t 1 1 deep")]);
    let d = parse_with("use \"parts/my file.wf\"", None, &m);
    assert!(d.warnings.is_empty(), "{:?}", msgs(&d));
    assert_eq!(d.items.len(), 1);
    assert_eq!(d.items[0].file.as_deref(), Some("parts/inner.wf"));
}

#[test]
fn canvas_statements_in_an_included_file_are_ignored_silently() {
    let m = Mem::new(&[("p.wf", "100x100; phone; s 50 60; g 8 8; style sketch; t 1 1 x")]);
    let d = parse_with("tablet; use p.wf", None, &m);
    assert!(d.warnings.is_empty(), "{:?}", msgs(&d));
    assert_eq!((d.w, d.h), (820.0, 1180.0));
    assert_eq!((d.gx, d.gy), (0.0, 0.0));
    assert_eq!(d.style, None);
    assert_eq!(d.items.len(), 1);
    // the top file still sets it
    let d = parse_with("use p.wf; 200x100", None, &m);
    assert_eq!((d.w, d.h), (200.0, 100.0));
}

#[test]
fn layer_set_in_an_included_file_is_local() {
    let m = Mem::new(&[("p.wf", "z 5; t 1 1 in")]);
    let d = parse_with("z 2; t 1 1 before; use p.wf; t 1 1 after", None, &m);
    let z: Vec<f64> = d.items.iter().map(|i| i.z).collect();
    assert_eq!(z, [2.0, 5.0, 2.0]);
    // the includer's layer is the starting layer of the part
    let m = Mem::new(&[("q.wf", "t 1 1 in")]);
    let d = parse_with("z 3; use q.wf", None, &m);
    assert_eq!(d.items[0].z, 3.0);
}

#[test]
fn same_file_twice_is_not_a_cycle() {
    let m = Mem::new(&[("p.wf", "t 1 1 x")]);
    let d = parse_with("use p.wf; use p.wf", None, &m);
    assert_eq!(d.items.len(), 2);
    assert!(d.warnings.is_empty());
}

#[test]
fn cycle_is_skipped_with_the_chain() {
    let m = Mem::new(&[("a.wf", "t 1 1 a; use b.wf"), ("b.wf", "t 2 2 b; use a.wf")]);
    let d = parse_with("use a.wf", Some("main.wf"), &m);
    assert_eq!(d.items.len(), 2);
    assert_eq!(msgs(&d), ["b.wf line 1: \"use a.wf\": use cycle: a.wf -> b.wf -> a.wf"]);
    // the top file is on the chain too
    let d = parse_with("use b.wf", Some("a.wf"), &m);
    assert_eq!(msgs(&d), ["b.wf line 1: \"use a.wf\": use cycle: a.wf -> b.wf -> a.wf"]);
    let m = Mem::new(&[("self.wf", "use self.wf")]);
    let d = parse_with("use self.wf", None, &m);
    assert_eq!(msgs(&d), ["self.wf line 1: \"use self.wf\": use cycle: self.wf -> self.wf"]);
}

#[test]
fn depth_limit() {
    // f1 uses f2 ... f16 uses f17: 16 nested files are fine, the 17th is too deep
    let names: Vec<String> = (1..=17).map(|i| format!("f{}.wf", i)).collect();
    let bodies: Vec<String> = (1..=17).map(|i| if i < 17 { format!("t {} 1 n{}; use f{}.wf", i, i, i + 1) } else { "t 1 1 end".to_string() }).collect();
    let files: HashMap<&'static str, &'static str> = names
        .iter()
        .zip(&bodies)
        .map(|(n, b)| (&*Box::leak(n.clone().into_boxed_str()), &*Box::leak(b.clone().into_boxed_str())))
        .collect();
    let d = parse_with("use f1.wf", None, &Mem(files));
    assert_eq!(d.items.len(), 16);
    assert_eq!(msgs(&d), ["f16.wf line 1: \"use f17.wf\": use: too deep (more than 16 nested files)"]);
}

#[test]
fn include_count_is_capped() {
    // f1 includes f2 twice, f2 includes f3 twice ... f12 is a leaf: 2^12 inclusions without a cap
    let names: Vec<String> = (1..=12).map(|i| format!("f{}.wf", i)).collect();
    let bodies: Vec<String> = (1..=12).map(|i| if i < 12 { format!("use f{0}.wf\nuse f{0}.wf", i + 1) } else { "t 1 1 leaf".to_string() }).collect();
    let files: HashMap<&'static str, &'static str> = names
        .iter()
        .zip(&bodies)
        .map(|(n, b)| (&*Box::leak(n.clone().into_boxed_str()), &*Box::leak(b.clone().into_boxed_str())))
        .collect();
    let d = parse_with("use f1.wf", None, &Mem(files));
    let w = msgs(&d);
    assert_eq!(w.len(), 1, "{:?}", w);
    assert!(w[0].contains("use: more than 256 included files, the rest are skipped"), "{}", w[0]);
    assert!(d.items.len() < 256);
}

#[test]
fn missing_file_and_empty_path() {
    let d = parse_with("use nope.wf\nuse\nuse \"\"", None, &Mem::new(&[]));
    assert_eq!(
        msgs(&d),
        [
            "line 1: \"use nope.wf\": use: cannot read \"nope.wf\": no such file or directory",
            "line 2: \"use\": use needs a file path",
            "line 3: \"use \"\"\": use needs a file path",
        ]
    );
}

#[test]
fn no_files_resolver_skips_use() {
    let d = parse("t 1 1 a; use x.wf; t 2 2 b");
    assert_eq!(d.items.len(), 2);
    assert_eq!(msgs(&d), ["line 1: \"use x.wf\": use needs files; not available here"]);
    // the source order of warnings is kept
    let d = parse("use x.wf\nbogus\nuse y.wf");
    assert_eq!(d.warnings.iter().map(|w| w.line).collect::<Vec<_>>(), [1, 2, 3]);
}

#[test]
fn warnings_name_file_and_line() {
    let m = Mem::new(&[("parts/h.wf", "t 1 1 ok\n\nbogus 1 2")]);
    let d = parse_with("use parts/h.wf", None, &m);
    assert_eq!(msgs(&d), ["parts/h.wf line 3: \"bogus 1 2\": unknown command \"bogus\""]);
    assert_eq!(d.warnings[0].file.as_deref(), Some("parts/h.wf"));
    // a layout warning (clamped coordinate) of an included item carries the file too
    let m = Mem::new(&[("big.wf", "t 5000000 1 far")]);
    let r = render_auto_with("use big.wf", None, &m, None, None, None);
    assert!(r.warnings.iter().any(|w| w.file.as_deref() == Some("big.wf") && w.line == 1), "{:?}", r.warnings);
}

#[test]
fn check_orders_by_expanded_statement_order() {
    let m = Mem::new(&[("p.wf", "bogus a\nt 1 1 x\nt 2 2 y\nbogus b")]);
    let d = parse_with("t 1 1 top\nuse p.wf\nbogus c\nbtn 0 0 50 50 A\nbtn 10 10 60 60 B", None, &m);
    let r = check(&d, "", None);
    let w: Vec<String> = r.warnings.iter().map(|w| w.to_string()).collect();
    assert_eq!(
        w,
        [
            "p.wf line 1: \"bogus a\": unknown command \"bogus\"",
            "p.wf line 4: \"bogus b\": unknown command \"bogus\"",
            "line 3: \"bogus c\": unknown command \"bogus\"",
        ]
    );
    // single-file output keeps plain line order
    let r = check(&parse("bogus 1\nbogus 2; bogus 3"), "", None);
    assert_eq!(r.warnings.iter().map(|w| w.line).collect::<Vec<_>>(), [1, 2, 2]);
}

#[test]
fn check_keeps_each_inclusion_at_its_own_use() {
    let m = Mem::new(&[("p.wf", "bogus a")]);
    let d = parse_with("use p.wf\nbogus mid\nuse p.wf", None, &m);
    let w: Vec<String> = check(&d, "", None).warnings.iter().map(|w| w.to_string()).collect();
    assert_eq!(
        w,
        [
            "p.wf line 1: \"bogus a\": unknown command \"bogus\"",
            "line 2: \"bogus mid\": unknown command \"bogus\"",
            "p.wf line 1: \"bogus a\": unknown command \"bogus\"",
        ]
    );
}

#[test]
fn findings_name_file_and_line() {
    let m = Mem::new(&[("p.wf", "t 1 1 x\nbtn 10 10 100 50 A\nbtn 20 20 110 60 B")]);
    let d = parse_with("btn 200 200 300 240 top\nuse p.wf", None, &m);
    let r = check(&d, "", None);
    let f = r.findings.iter().find(|f| f.msg.contains("overlaps")).expect("an overlap");
    assert_eq!((f.file.as_deref(), f.line, f.other_file.as_deref(), f.other_line), (Some("p.wf"), 3, Some("p.wf"), Some(2)));
    assert!(r.human().contains("overlap: btn \"B\" overlaps btn \"A\"\n --> p.wf:3:1\n"), "{}", r.human());
    assert!(r.json().contains("\"file\":\"p.wf\",\"line\":3"));
    // an overlap between the top file and a part names both
    let d = parse_with("btn 10 10 100 50 top\nuse p.wf", None, &m);
    let r = check(&d, "", None);
    let f = r.findings.iter().find(|f| f.other_file.is_none() && f.file.is_some()).expect("a cross-file overlap");
    assert_eq!(f.other_line, Some(1));
    assert!(r.human().contains("overlaps `btn` at line 1 in the top file"), "{}", r.human());
    // output of a document without includes has no file keys
    let r = check(&parse("btn 10 10 100 50 a; btn 20 20 110 60 b"), "", None);
    assert!(!r.json().contains("file"));
}

#[test]
fn only_wf_files_are_included_and_others_are_not_read() {
    let m = Mem::new(&[("notes.txt", "t 1 1 x"), ("notes", "t 1 1 x"), ("a.WF", "t 1 1 up"), ("dir.wf.bak", "t 1 1 x")]);
    for p in ["notes.txt", "notes", "dir.wf.bak", "wf", ".wf"] {
        let d = parse_with(&format!("use {}", p), None, &m);
        assert!(d.items.is_empty(), "{}", p);
        assert_eq!(msgs(&d), [format!("line 1: \"use {}\": use only takes .wf files; \"{}\" skipped", p, p)]);
    }
    let d = parse_with("use a.WF", None, &m);
    assert!(d.warnings.is_empty(), "{:?}", msgs(&d));
    assert_eq!(d.items.len(), 1);
}
