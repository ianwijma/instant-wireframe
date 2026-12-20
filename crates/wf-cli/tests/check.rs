use std::path::PathBuf;
use std::process::{Command, Output};

fn dir(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Runs `wf --no-config`, so a config file on the machine cannot change the result.
fn wf(cwd: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wf")).arg("--no-config").args(args).current_dir(cwd).output().unwrap()
}

/// Runs `wf` with XDG_CONFIG_HOME pointing at `cfg_home`, which holds `instant-wireframe/config.yaml`.
fn wf_with_config(cwd: &PathBuf, cfg_home: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wf"))
        .env("XDG_CONFIG_HOME", cfg_home)
        .env_remove("APPDATA")
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap()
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
    assert!(s.contains(" --> <input>:1:1\n"), "{}", s);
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
fn check_text_is_rustc_style_without_colour_on_a_pipe() {
    let d = dir("diag");
    let o = wf(&d, &["--check", "t 1 1 ok\n  buton \"Sign in\""]);
    assert_eq!(code(&o), 3);
    let s = out(&o);
    assert!(s.contains("warning: unknown command \"buton\"\n --> <input>:2:3\n  |\n2 |   buton \"Sign in\"\n  |   ^^^^^ not a known element\n  |\n  = help: did you mean `button`?\n"), "{}", s);
    assert!(!s.contains('\x1b'), "{:?}", s);
    // NO_COLOR changes nothing on a pipe either, and the summary line stays last
    assert!(s.trim_end().lines().last().unwrap().starts_with("check: "));
}

#[test]
fn check_json_warnings_carry_the_diagnostic_fields() {
    let d = dir("diagjson");
    let o = wf(&d, &["--check", "--json", "  buton \"Sign in\""]);
    let s = out(&o);
    for key in ["\"column\":3", "\"end_column\":8", "\"label\":\"not a known element\"", "\"help\":\"did you mean `button`?\"", "\"severity\":\"warning\"", "\"source_line\":\"  buton"] {
        assert!(s.contains(key), "missing {} in {}", key, s);
    }
}

#[test]
fn check_uses_the_config_style_unless_no_config() {
    let d = dir("cfgstyle");
    let home = d.join("xdg");
    std::fs::create_dir_all(home.join("instant-wireframe")).unwrap();
    std::fs::write(home.join("instant-wireframe/config.yaml"), "style: sketch\n").unwrap();
    let src = "btn 10 10 60 40 Save";
    let with = out(&wf_with_config(&d, &home, &["--check", "--json", src]));
    assert!(with.contains("\"style\":\"sketch\""), "{}", with);
    let without = out(&wf_with_config(&d, &home, &["--no-config", "--check", "--json", src]));
    assert!(without.contains("\"style\":\"clean\""), "{}", without);
}

#[test]
fn check_style_list_skips_unknown_names_with_a_warning() {
    let d = dir("stylelist");
    let src = "phone; btn 16 700 374 748 Go";
    let o = wf(&d, &["--check", "--json", "-s", "sketch,foo", "-o", "l1.png", src]);
    assert_eq!(code(&o), 3);
    let s = out(&o);
    assert!(s.contains("unknown style \\\"foo\\\""), "{}", s);
    assert!(s.contains("\"style\":\"sketch\""), "{}", s);
    let o = wf(&d, &["--check", "--json", "-s", "foo,sketch", "-o", "l2.png", src]);
    let s = out(&o);
    assert!(s.contains("unknown style \\\"foo\\\""), "{}", s);
    assert!(s.contains("\"style\":\"sketch\""), "{}", s);
}

#[test]
fn glyph_widths_give_real_overflow() {
    let d = dir("glyphs");
    let o = wf(&d, &["--check", "btn 10 10 60 40 A very long button label"]);
    assert_eq!(code(&o), 4);
    assert!(out(&o).contains("text-overflow"));
}
