use std::path::PathBuf;
use std::process::{Command, Output};

fn dir(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn wf(cwd: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wf")).args(args).current_dir(cwd).output().unwrap()
}

fn code(o: &Output) -> i32 {
    o.status.code().unwrap()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}

#[test]
fn exit_codes_clean_warnings_findings() {
    let d = dir("exit");
    assert_eq!(code(&wf(&d, &["--check", "t 10 10 hi"])), 0);
    assert_eq!(code(&wf(&d, &["--check", "foo"])), 3);
    assert_eq!(code(&wf(&d, &["--check", "b 0 0 100 100; b 50 50 150 150"])), 4);
    assert_eq!(code(&wf(&d, &["--check", "foo; b 0 0 100 100; b 50 50 150 150"])), 4);
}

#[test]
fn plain_render_exits_zero_even_with_warnings() {
    let d = dir("plain");
    let o = wf(&d, &["foo", "-o", "p.svg"]);
    assert_eq!(code(&o), 0);
    assert!(String::from_utf8_lossy(&o.stderr).contains("warning: line 1"));
    assert!(d.join("p.svg").exists());
}

#[test]
fn usage_errors_exit_one() {
    let d = dir("usage");
    assert_eq!(code(&wf(&d, &["--json", "t 1 1 a"])), 1);
    assert_eq!(code(&wf(&d, &["--check", "-f", "does-not-exist.wf"])), 1);
    assert_eq!(code(&wf(&d, &["--check", "-s"])), 1);
}

#[test]
fn check_without_o_writes_no_image() {
    let d = dir("noimage");
    let _ = std::fs::remove_file(d.join("wf.png"));
    let o = wf(&d, &["--check", "t 10 10 hi"]);
    assert_eq!(code(&o), 0);
    assert!(!d.join("wf.png").exists());
    assert!(out(&o).starts_with("check: 0 findings (0 overlap, 0 outside, 0 text-overflow, 0 hidden), 0 warnings, 1 items, width: glyphs"));
}

#[test]
fn check_with_o_also_renders() {
    let d = dir("withimage");
    let _ = std::fs::remove_file(d.join("a.svg"));
    let o = wf(&d, &["--check", "b 0 0 100 100; b 50 50 150 150", "-o", "a.svg"]);
    assert_eq!(code(&o), 4);
    assert!(d.join("a.svg").exists());
    assert!(out(&o).contains("overlap"));
}

#[test]
fn human_and_items_output() {
    let d = dir("human");
    let o = wf(&d, &["--check", "--items", "foo\nbtn 16 700 374 748 Save"]);
    let s = out(&o);
    assert!(s.contains("line 2 btn [16,700,374,748] z0 docked=no\n"), "{}", s);
    assert!(s.contains("line 1 warning: "), "{}", s);
    assert!(s.trim_end().lines().last().unwrap().starts_with("check: "));
    // items only on request
    assert!(!out(&wf(&d, &["--check", "btn 16 700 374 748 Save"])).contains("[16,700,374,748]"));
}

#[test]
fn json_output_has_the_documented_keys() {
    let d = dir("json");
    let o = wf(&d, &["--check", "--json", "foo\nb 0 0 100 100 A\nb 50 50 150 150 B"]);
    assert_eq!(code(&o), 4);
    let s = out(&o);
    for key in [
        "\"version\":1",
        "\"style\":\"clean\"",
        "\"canvas\":{\"w\":390,\"h\":844}",
        "\"width_method\":\"glyphs\"",
        "\"warnings\":[{\"line\":1",
        "\"items\":[{\"line\":2,\"op\":\"b\"",
        "\"findings\":[{\"kind\":\"overlap\",\"line\":3",
        "\"other_line\":2",
        "\"summary\":{\"findings\":1,\"overlap\":1",
    ] {
        assert!(s.contains(key), "missing {} in {}", key, s);
    }
}

#[test]
fn glyph_widths_give_real_overflow() {
    let d = dir("glyphs");
    let o = wf(&d, &["--check", "btn 10 10 60 40 A very long button label"]);
    assert_eq!(code(&o), 4);
    assert!(out(&o).contains("text-overflow"));
}
