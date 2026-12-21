use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn dir(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Runs `wf --no-config`, so a config file on the machine cannot change the result.
fn wf(cwd: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wf")).arg("--no-config").args(args).current_dir(cwd).output().unwrap()
}

/// Runs `wf validate [--no-config] <args>` with `src` on stdin (no stdin when `None`).
/// With `cfg_home` the config file under it is read (no `--no-config`).
fn run_validate(cwd: &PathBuf, cfg_home: Option<&PathBuf>, args: &[&str], src: Option<&str>) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_wf"));
    c.arg("validate");
    match cfg_home {
        Some(h) => {
            c.env("XDG_CONFIG_HOME", h).env_remove("APPDATA");
        }
        None => {
            c.arg("--no-config");
        }
    }
    c.args(args).current_dir(cwd).stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(if src.is_some() { Stdio::piped() } else { Stdio::null() });
    let mut child = c.spawn().unwrap();
    if let Some(s) = src {
        // wf may exit early (usage error) and close the pipe; ignore BrokenPipe.
        let _ = child.stdin.take().unwrap().write_all(s.as_bytes());
    }
    child.wait_with_output().unwrap()
}

/// `wf validate --no-config <args>` on the text `src` (read from stdin).
fn validate(cwd: &PathBuf, args: &[&str], src: &str) -> Output {
    run_validate(cwd, None, args, Some(src))
}

fn code(o: &Output) -> i32 {
    o.status.code().unwrap()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

#[test]
fn exit_codes_clean_warnings_findings() {
    let d = dir("exit");
    assert_eq!(code(&validate(&d, &[], "t 10 10 hi")), 0);
    assert_eq!(code(&validate(&d, &[], "foo")), 3);
    assert_eq!(code(&validate(&d, &[], "b 0 0 100 100; b 50 50 150 150")), 4);
    assert_eq!(code(&validate(&d, &[], "foo; b 0 0 100 100; b 50 50 150 150")), 4);
}

#[test]
fn plain_render_exits_zero_even_with_warnings() {
    let d = dir("plain");
    let o = wf(&d, &["foo", "-o", "p.svg"]);
    assert_eq!(code(&o), 0);
    // the full rustc-style block, no colour on a pipe
    let e = err(&o);
    assert!(e.starts_with("warning: unknown command \"foo\"\n --> <input>:1:1\n"), "{}", e);
    assert!(!e.contains('\x1b'), "{:?}", e);
    assert!(d.join("p.svg").exists());
}

#[test]
fn plain_render_names_the_file_in_its_diagnostics() {
    let d = dir("plainfile");
    std::fs::write(d.join("a.wf"), "t 1 1 ok\nfoo").unwrap();
    let o = wf(&d, &["-f", "a.wf", "-o", "p.svg"]);
    assert_eq!(code(&o), 0);
    assert!(err(&o).contains(" --> a.wf:2:1\n"), "{}", err(&o));
}

#[test]
fn usage_errors_exit_one() {
    let d = dir("usage");
    assert_eq!(code(&wf(&d, &["--json", "t 1 1 a"])), 1);
    assert!(err(&wf(&d, &["--json", "t 1 1 a"])).contains("wf validate"));
    assert_eq!(code(&run_validate(&d, None, &["-f", "does-not-exist.wf"], None)), 1);
    assert_eq!(code(&run_validate(&d, None, &["-s"], None)), 1);
}

#[test]
fn check_flag_is_gone() {
    let d = dir("nocheck");
    let o = wf(&d, &["--check", "t 10 10 hi"]);
    assert_eq!(code(&o), 1);
    assert!(err(&o).contains("wf validate"), "{}", err(&o));
    // validate must come first
    assert_eq!(code(&wf(&d, &["--json", "validate", "t 1 1 a"])), 1);
}

#[test]
fn validate_takes_one_file_and_no_o() {
    let d = dir("validatefile");
    std::fs::write(d.join("a.wf"), "t 1 1 ok\nfoo").unwrap();
    std::fs::write(d.join("b.wf"), "t 1 1 ok").unwrap();
    let o = run_validate(&d, None, &["a.wf"], None);
    assert_eq!(code(&o), 3);
    assert!(out(&o).contains(" --> a.wf:2:1\n"), "{}", out(&o));
    let o = run_validate(&d, None, &["-f", "a.wf"], None);
    assert_eq!(code(&o), 3);
    assert_eq!(code(&run_validate(&d, None, &["b.wf"], None)), 0);
    // more than one positional, a positional and -f, and -o are usage errors
    assert_eq!(code(&run_validate(&d, None, &["a.wf", "b.wf"], None)), 1);
    assert_eq!(code(&run_validate(&d, None, &["a.wf", "-f", "b.wf"], None)), 1);
    let _ = std::fs::remove_file(d.join("x.svg"));
    let o = run_validate(&d, None, &["a.wf", "-o", "x.svg"], None);
    assert_eq!(code(&o), 1);
    assert!(!d.join("x.svg").exists());
}

#[test]
fn validate_without_o_writes_no_image() {
    let d = dir("noimage");
    let _ = std::fs::remove_file(d.join("wf.png"));
    let o = validate(&d, &[], "t 10 10 hi");
    assert_eq!(code(&o), 0);
    assert!(!d.join("wf.png").exists());
    assert!(out(&o).starts_with("check: 0 findings (0 overlap, 0 outside, 0 text-overflow, 0 hidden), 0 warnings, 1 items, width: glyphs"));
}

#[test]
fn validate_with_o_is_a_usage_error() {
    let d = dir("withimage");
    let _ = std::fs::remove_file(d.join("a.svg"));
    let o = validate(&d, &["-o", "a.svg"], "b 0 0 100 100; b 50 50 150 150");
    assert_eq!(code(&o), 1);
    assert!(!d.join("a.svg").exists());
}

#[test]
fn human_and_items_output() {
    let d = dir("human");
    let o = validate(&d, &["--items"], "foo\nbtn 16 700 374 748 Save");
    let s = out(&o);
    assert!(s.contains("line 2 btn [16,700,374,748] z0 docked=no\n"), "{}", s);
    assert!(s.contains(" --> <input>:1:1\n"), "{}", s);
    assert!(s.trim_end().lines().last().unwrap().starts_with("check: "));
    // items only on request
    assert!(!out(&validate(&d, &[], "btn 16 700 374 748 Save")).contains("[16,700,374,748]"));
}

#[test]
fn json_output_has_the_documented_keys() {
    let d = dir("json");
    let o = validate(&d, &["--json"], "foo\nb 0 0 100 100 A\nb 50 50 150 150 B");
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
fn validate_text_is_rustc_style_without_colour_on_a_pipe() {
    let d = dir("diag");
    let o = validate(&d, &[], "t 1 1 ok\n  buton \"Sign in\"");
    assert_eq!(code(&o), 3);
    let s = out(&o);
    assert!(s.contains("warning: unknown command \"buton\"\n --> <input>:2:3\n  |\n2 |   buton \"Sign in\"\n  |   ^^^^^ not a known element\n  |\n  = help: did you mean `button`?\n"), "{}", s);
    assert!(!s.contains('\x1b'), "{:?}", s);
    // NO_COLOR changes nothing on a pipe either, and the summary line stays last
    assert!(s.trim_end().lines().last().unwrap().starts_with("check: "));
}

#[test]
fn validate_findings_are_rustc_style_blocks() {
    let d = dir("findingblock");
    let o = validate(&d, &[], "b 0 0 100 100 A\nb 50 50 150 150 B");
    assert_eq!(code(&o), 4);
    let s = out(&o);
    assert!(s.starts_with("overlap: b \"B\" overlaps b \"A\"\n --> <input>:2:1\n"), "{}", s);
    assert!(s.contains("^ overlaps `b` at line 1\n"), "{}", s);
}

#[test]
fn validate_json_warnings_carry_the_diagnostic_fields() {
    let d = dir("diagjson");
    let o = validate(&d, &["--json"], "  buton \"Sign in\"");
    let s = out(&o);
    for key in ["\"column\":3", "\"end_column\":8", "\"label\":\"not a known element\"", "\"help\":\"did you mean `button`?\"", "\"severity\":\"warning\"", "\"kind\":\"warning\"", "\"source_line\":\"  buton"] {
        assert!(s.contains(key), "missing {} in {}", key, s);
    }
}

#[test]
fn validate_uses_the_config_style_unless_no_config() {
    let d = dir("cfgstyle");
    let home = d.join("xdg");
    std::fs::create_dir_all(home.join("instant-wireframe")).unwrap();
    std::fs::write(home.join("instant-wireframe/config.yaml"), "style: sketch\n").unwrap();
    let src = "btn 10 10 60 40 Save";
    let with = out(&run_validate(&d, Some(&home), &["--json"], Some(src)));
    assert!(with.contains("\"style\":\"sketch\""), "{}", with);
    let without = out(&run_validate(&d, Some(&home), &["--no-config", "--json"], Some(src)));
    assert!(without.contains("\"style\":\"clean\""), "{}", without);
}

#[test]
fn validate_style_list_skips_unknown_names_with_a_warning() {
    let d = dir("stylelist");
    let src = "phone; btn 16 700 374 748 Go";
    let o = validate(&d, &["--json", "-s", "sketch,foo"], src);
    assert_eq!(code(&o), 3);
    let s = out(&o);
    assert!(s.contains("unknown style \\\"foo\\\""), "{}", s);
    assert!(s.contains("\"style\":\"sketch\""), "{}", s);
    let o = validate(&d, &["--json", "-s", "foo,sketch"], src);
    let s = out(&o);
    assert!(s.contains("unknown style \\\"foo\\\""), "{}", s);
    assert!(s.contains("\"style\":\"sketch\""), "{}", s);
}

#[test]
fn glyph_widths_give_real_overflow() {
    let d = dir("glyphs");
    let o = validate(&d, &[], "btn 10 10 60 40 A very long button label");
    assert_eq!(code(&o), 4);
    assert!(out(&o).contains("text-overflow"));
}
