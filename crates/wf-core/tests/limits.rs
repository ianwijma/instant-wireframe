//! Every limit, tested with values just above the cap.

use wf_core::{parse, render, style_names, Opts};

fn msgs(src: &str) -> Vec<String> {
    parse(src).warnings.iter().map(|w| w.msg.clone()).collect()
}

fn svg(src: &str) -> String {
    render(src, &Opts::default()).svg
}

fn assert_clean_svg(s: &str) {
    for bad in ["NaN", "inf", "width=\"-", "height=\"-", " r=\"-", "rx=\"-", "ry=\"-", "font-size=\"-"] {
        assert!(!s.contains(bad), "found {bad:?} in {}", &s[..s.len().min(600)]);
    }
}

#[test]
fn canvas_sides() {
    let d = parse("8193x100");
    assert_eq!((d.w, d.h), (8192.0, 100.0));
    assert_eq!(d.warnings[0].msg, "canvas width: you entered 8193, using 8192");
    let d = parse("100x8193");
    assert_eq!(d.h, 8192.0);
    let d = parse("0x0");
    assert_eq!((d.w, d.h), (1.0, 1.0));
    assert_eq!(d.warnings.len(), 2);
    let d = parse("s 9000 50");
    assert_eq!(d.w, 8192.0);
    assert_eq!(d.warnings.len(), 1);
    let d = parse("8192x2048");
    assert!(d.warnings.is_empty());
}

#[test]
fn canvas_area() {
    let d = parse("8192x2049");
    assert_eq!((d.w, d.h), (8192.0, 2048.0));
    assert_eq!(d.warnings.len(), 1);
    assert!(d.warnings[0].msg.starts_with("canvas area: "));
    let d = parse("s 4097 4097");
    assert!(d.w * d.h <= 16_777_216.0);
    // the warning names the original values, not the clamped sides
    let d = parse("s 9000 9000");
    let area = d.warnings.iter().find(|w| w.msg.starts_with("canvas area: ")).expect("area warning");
    assert_eq!(area.msg, "canvas area: you entered 9000x9000, using 8192x2048");
}

#[test]
fn digit_runs_that_overflow_are_clamped() {
    let big = "9".repeat(400);
    let d = parse(&format!("{big}x{big}"));
    assert_eq!(d.w, 8192.0);
    assert!(d.h * d.w <= 16_777_216.0);
    let d = parse(&format!("t {big} 5 x .z{big}"));
    assert_eq!(d.items[0].nums[0], 1_000_000.0);
    assert_eq!(d.items[0].z, 1_000_000.0);
    // the entered value in the warning is shortened
    assert!(d.warnings[0].msg.contains("..."));
    assert!(d.warnings[0].msg.len() < 80);
    assert_clean_svg(&svg(&format!("t {big} 5 x .z{big} .{big}")));
}

#[test]
fn coordinates() {
    let d = parse("t 1000001 -1000001 x");
    assert_eq!(d.items[0].nums, vec![1_000_000.0, -1_000_000.0]);
    assert_eq!(d.warnings.len(), 2);
    assert_eq!(d.warnings[0].msg, "coordinate: you entered 1000001, using 1000000");
    assert!(msgs("t 1000000 -1000000 x").is_empty());
}

#[test]
fn coordinates_after_grid_scaling() {
    // 390 / 0.01 px per grid unit puts x = 100 at 3.9 million px, so it is clamped again
    let r = render("g 0.01 0.01; t 100 100 x", &Opts::default());
    assert!(r.warnings.iter().any(|w| w.msg.starts_with("coordinate: you entered")), "{:?}", r.warnings);
    assert_clean_svg(&r.svg);
}

#[test]
fn grid_divisors() {
    let d = parse("g 10001 0.001");
    assert_eq!((d.gx, d.gy), (10000.0, 0.01));
    assert_eq!(d.warnings.len(), 2);
    let d = parse("g -0.001 -20000");
    assert_eq!((d.gx, d.gy), (-0.01, -10000.0));
    let d = parse("g 0 0");
    assert_eq!((d.gx, d.gy), (0.0, 0.0));
    assert!(d.warnings.is_empty());
    assert!(msgs("g 24 15").is_empty());
}

#[test]
fn layers() {
    let d = parse("z 1000001; t 1 1 a .z-5");
    assert_eq!(d.items[0].z, 1_000_000.0);
    assert_eq!(d.warnings.len(), 1);
    let d = parse("t 1 1 a .z1000001");
    assert_eq!(d.items[0].z, 1_000_000.0);
    assert_eq!(d.warnings[0].msg, "layer: you entered 1000001, using 1000000");
    assert!(msgs("t 1 1 a .z1000000").is_empty());
}

#[test]
fn radius() {
    let d = parse("b 1 2 3 4 .r1000001");
    assert_eq!(d.items[0].rad, Some(1_000_000.0));
    assert_eq!(d.warnings[0].msg, "radius: you entered 1000001, using 1000000");
    assert_clean_svg(&svg("b 1 2 30 40 x .r1000000"));
}

#[test]
fn text_size() {
    let d = parse("t 1 1 x .513");
    assert_eq!(d.items[0].size, Some(512.0));
    assert_eq!(d.warnings[0].msg, "text size: you entered 513, using 512");
    assert!(msgs("t 1 1 x .512").is_empty());
    assert!(msgs("t 1 1 x .1").is_empty());
}

#[test]
fn percent_and_dim() {
    let d = parse("slider 0 0 10 10 .p101");
    assert_eq!(d.items[0].pct, Some(100.0));
    assert_eq!(d.warnings[0].msg, "percent: you entered 101, using 100");
    let d = parse("dim 101");
    assert_eq!(d.items[0].nums, vec![100.0]);
    assert_eq!(d.warnings[0].msg, "dim: you entered 101, using 100");
    let d = parse("dim -1");
    assert_eq!(d.items[0].nums, vec![0.0]);
    assert!(msgs("dim 100; dim 0").is_empty());
}

#[test]
fn counts() {
    let d = parse("chart 0 0 10 10 .n1001");
    assert_eq!(d.items[0].count, Some(1000.0));
    assert_eq!(d.warnings[0].msg, "count: you entered 1001, using 1000");
    let s = svg("table 0 0 200 100 A|B|C .n1000");
    assert_clean_svg(&s);
    assert!(msgs("list 0 0 10 10 .n1000").is_empty());
}

#[test]
fn parts_per_label() {
    let many = vec!["x"; 101].join("|");
    let r = render(&format!("seg 0 0 500 30 {many}"), &Opts::default());
    assert_eq!(r.warnings.len(), 1);
    assert!(r.warnings[0].msg.starts_with("parts: more than 100 parts"));
    assert_eq!(r.warnings[0].line, 1);
    let ok = vec!["x"; 100].join("|");
    assert!(render(&format!("seg 0 0 500 30 {ok}"), &Opts::default()).warnings.is_empty());
}

#[test]
fn blur_radius_and_count() {
    let d = parse("blur 51");
    assert_eq!(d.items[0].nums, vec![50.0]);
    assert_eq!(d.warnings[0].msg, "blur radius: you entered 51, using 50");
    let nine = vec!["blur 1"; 9].join(";");
    let d = parse(&nine);
    assert_eq!(d.items.len(), 8);
    assert_eq!(d.warnings.len(), 1);
    assert!(d.warnings[0].msg.contains("first 8"));
    assert!(parse(&vec!["blur 1"; 8].join(";")).warnings.is_empty());
}

#[test]
fn source_size() {
    // a comment keeps the test light: 1 MiB plus one byte
    let src = format!("t 1 1 a\n#{}", "x".repeat(1_048_576 - 9 + 1));
    assert_eq!(src.len(), 1_048_577);
    let d = parse(&src);
    assert_eq!(d.warnings.len(), 1);
    assert_eq!(d.warnings[0].msg, "source size: you entered 1048577 bytes, using 1048576");
    assert_eq!(d.items.len(), 1);
    // exactly at the cap is fine
    assert!(parse(&src[..1_048_576]).warnings.is_empty());
}

#[test]
fn source_cut_keeps_char_boundary() {
    let src = format!("t 1 1 a\n#{}", "é".repeat(524_288));
    let d = parse(&src);
    assert_eq!(d.warnings.len(), 1);
    assert_eq!(d.items.len(), 1);
}

#[test]
fn statement_count() {
    let src = "t 1 1 a;".repeat(10_001);
    let d = parse(&src);
    assert_eq!(d.items.len(), 10_000);
    assert_eq!(d.warnings.len(), 1);
    assert_eq!(d.warnings[0].msg, "statements: you entered 10001, using 10000");
    assert!(parse(&"t 1 1 a;".repeat(10_000)).warnings.is_empty());
}

#[test]
fn scale_option_and_seed_option() {
    let r = render("t 1 1 x", &Opts { scale: Some(16.5), ..Opts::default() });
    assert_eq!(r.warnings[0].to_string(), "-x scale: you entered 16.5, using 16");
    let r = render("t 1 1 x", &Opts { scale: Some(f64::NAN), ..Opts::default() });
    assert_eq!(r.warnings.len(), 1);
    assert_clean_svg(&r.svg);
    let r = render("t 1 1 x", &Opts { seed: Some(f64::INFINITY), ..Opts::default() });
    assert_eq!(r.warnings.len(), 1);
}

#[test]
fn degenerate_boxes_never_give_invalid_svg() {
    for src in [
        "b 10 10 10 10 x",
        "b 50 50 10 10 x .r20",
        "btn 5 5 5 5 Go",
        "prog 10 10 10 10 .p0",
        "chk 0 0 0 0 x",
        "o 0 0 0 0 x",
        "table 0 0 1 1 A|B|C",
        "card 0 0 3 3 x",
        "slider 0 0 0 0",
        "toast x; modal x; sheet x; kbd; nav x; tabs a|b; status",
    ] {
        for s in style_names() {
            let r = render(&format!("1x1; {src}"), &Opts { style: Some(s.to_string()), ..Opts::default() });
            assert_clean_svg(&r.svg);
            let r = render(src, &Opts { style: Some(s.to_string()), ..Opts::default() });
            assert_clean_svg(&r.svg);
        }
    }
}

#[test]
fn huge_boxes_stay_bounded() {
    // loops are bounded by the iteration cap, so these finish quickly and stay small
    for s in ["sketch", "drawn", "notebook"] {
        let r = render(
            "b -1000000 -1000000 1000000 1000000 x .f; card -1000000 -1000000 1000000 1000000 x; p -1000000 -1000000 1000000 1000000",
            &Opts { style: Some(s.to_string()), ..Opts::default() },
        );
        assert_clean_svg(&r.svg);
        assert!(r.svg.len() < 4_000_000, "{s}: {}", r.svg.len());
    }
}

#[test]
fn spec_rulers_are_bounded() {
    let r = render("8192x2048; b 1 1 5 5", &Opts { style: Some("spec".into()), ..Opts::default() });
    assert_clean_svg(&r.svg);
}
