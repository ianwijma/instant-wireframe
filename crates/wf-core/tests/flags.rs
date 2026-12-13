use wf_core::{parse, render, render_auto, sheet, Opts, SheetOpts};

fn msgs(src: &str) -> Vec<String> {
    parse(src).warnings.iter().map(|w| w.msg.clone()).collect()
}

fn svg(src: &str) -> String {
    render(src, &Opts::default()).svg
}

#[test]
fn unknown_flag_stays_label_and_warns() {
    let d = parse("t 1 1 photo .jpg");
    assert_eq!(d.items[0].label, "photo .jpg");
    assert_eq!(
        msgs("t 1 1 photo .jpg"),
        vec!["unknown flag \".jpg\" on t, kept as label text (write \\.jpg to make it plain text)"]
    );
    // the scan stops there: flags left of it are label text too
    let d = parse("t 1 1 a .b .jpg");
    assert_eq!(d.items[0].label, "a .b .jpg");
    assert!(!d.items[0].has("b"));
}

#[test]
fn unknown_flag_on_a_box_names_the_command() {
    let m = msgs("btn 1 2 3 4 Go .zero");
    assert!(m[0].starts_with("unknown flag \".zero\" on btn"), "{m:?}");
}

#[test]
fn escaped_flag_words_are_plain_text() {
    let d = parse(r"t 1 1 photo \.jpg");
    assert!(d.warnings.is_empty());
    assert_eq!(d.items[0].label, "photo .jpg");
    let d = parse(r"t 1 1 v \.5");
    assert!(d.warnings.is_empty());
    assert_eq!(d.items[0].label, "v .5");
    assert_eq!(d.items[0].size, None);
    assert!(svg(r"t 1 1 photo \.jpg").contains(">photo .jpg<"));
}

#[test]
fn flag_with_no_effect_is_removed_and_warns() {
    let d = parse("btn 1 2 3 4 Go .d");
    assert_eq!(d.items[0].label, "Go");
    assert!(d.items[0].flags.is_empty());
    assert_eq!(d.warnings[0].msg, "flag \".d\" has no effect on btn");
    // h is always bold, .b changes nothing there
    assert_eq!(msgs("h 1 1 Title .b"), vec!["flag \".b\" has no effect on h"]);
    // radius on a line
    assert_eq!(msgs("l 1 2 3 4 .r4"), vec!["flag \".r4\" has no effect on l"]);
    // layer works everywhere, including dim and blur
    assert!(msgs("dim .z3; blur 2 .z4").is_empty());
}

#[test]
fn flags_that_work_do_not_warn() {
    for s in [
        "t 1 1 x .b .c",
        "n 1 1 x .r",
        "h 1 1 x .m",
        "b 1 2 3 4 x .f .d .r4",
        "i 1 2 3 4 .o",
        "a 1 2 3 4 .n .d",
        "btn 1 2 3 4 Go .s",
        "chk 1 2 3 4 Go .on",
        "radio 1 2 3 4 Go .on",
        "tog 1 2 3 4 Go .on",
        "chip 1 2 3 4 Go .f",
        "slider 1 2 3 4 .p20",
        "list 1 2 3 4 .n3",
        "t 1 1 x .20",
    ] {
        assert!(msgs(s).is_empty(), "{s}: {:?}", msgs(s));
    }
}

#[test]
fn leftmost_duplicate_wins() {
    assert_eq!(parse("t 1 1 x .12 .20").items[0].size, Some(12.0));
    assert_eq!(parse("t 1 1 x .z1 .z2").items[0].z, 1.0);
}

#[test]
fn typed_amounts() {
    let it = &parse("slider 0 0 100 20 .p30").items[0];
    assert_eq!((it.pct, it.size, it.count), (Some(30.0), None, None));
    let it = &parse("prog 0 0 100 20 .p0").items[0];
    assert_eq!(it.pct, Some(0.0));
    let it = &parse("list 0 0 100 100 .n0").items[0];
    assert_eq!(it.count, Some(0.0));
    let it = &parse("table 0 0 100 100 A|B .n7").items[0];
    assert_eq!(it.count, Some(7.0));
    let it = &parse("chart 0 0 100 100 .n3").items[0];
    assert_eq!(it.count, Some(3.0));
    let it = &parse("t 1 1 x .18").items[0];
    assert_eq!(it.size, Some(18.0));
}

#[test]
fn plain_number_on_typed_commands_warns_with_the_replacement() {
    let d = parse("slider 0 0 100 20 .65");
    assert_eq!(d.warnings[0].msg, "\".65\" is a text size; use .p65");
    assert_eq!(d.items[0].pct, None);
    assert_eq!(d.items[0].size, None);
    assert_eq!(msgs("prog 0 0 100 20 .40"), vec!["\".40\" is a text size; use .p40"]);
    for op in ["list", "table", "chart"] {
        let m = msgs(&format!("{op} 0 0 100 100 .4"));
        assert_eq!(m, vec!["\".4\" is a text size; use .n4"], "{op}");
    }
    // elsewhere it is plain "no effect"
    assert_eq!(msgs("btn 0 0 100 20 Go .14"), vec!["flag \".14\" has no effect on btn"]);
    // and the typed flags are refused on the wrong commands
    assert_eq!(msgs("t 1 1 x .p20"), vec!["flag \".p20\" has no effect on t"]);
    assert_eq!(msgs("slider 0 0 100 20 .n3"), vec!["flag \".n3\" has no effect on slider"]);
}

#[test]
fn zero_is_a_real_zero() {
    // .p0: the progress fill has no width
    assert!(svg("prog 10 10 110 30 .p0").contains("width=\"0\""));
    // .n0 draws no rows and no bars
    let full = svg("table 0 0 200 100 A|B");
    let none = svg("table 0 0 200 100 A|B .n0");
    assert!(none.matches("<path").count() < full.matches("<path").count());
    let rows = svg("list 0 0 200 100 .n4");
    let zero = svg("list 0 0 200 100 .n0");
    assert!(zero.matches("<path").count() < rows.matches("<path").count());
    let bars = svg("chart 0 0 200 100 .n3");
    let zero = svg("chart 0 0 200 100 .n0");
    assert!(zero.matches("<rect").count() < bars.matches("<rect").count());
    // .0 text size is clamped to 1 with a warning
    let d = parse("t 1 1 x .0");
    assert_eq!(d.items[0].size, Some(1.0));
    assert_eq!(d.warnings[0].msg, "text size: you entered 0, using 1");
}

#[test]
fn dockable_commands_with_a_few_numbers_warn_and_still_draw() {
    for n in 1..=3 {
        let nums: Vec<String> = (1..=n).map(|i| i.to_string()).collect();
        let d = parse(&format!("nav {} Title", nums.join(" ")));
        assert_eq!(
            d.warnings[0].msg,
            format!("has {n} number(s); 4 are needed for a rectangle, so it is docked and the numbers are label text")
        );
        assert!(d.items[0].nums.is_empty());
    }
    assert!(svg("nav 1 2 Title").contains("1 2 Title"));
    // four numbers or none: no warning
    assert!(msgs("nav 0 0 100 50 T; nav T").is_empty());
}

#[test]
fn size_and_grid_statements_need_two_numbers() {
    assert_eq!(msgs("s 100"), vec!["needs W H"]);
    assert_eq!(msgs("g 5"), vec!["needs GX GY"]);
    assert_eq!(msgs("s"), vec!["needs W H"]);
}

#[test]
fn command_names_are_ascii_only() {
    assert!(msgs("T 1 1 x").is_empty());
    assert_eq!(parse("T 1 1 x").items[0].op, "t");
    let d = parse("\u{ff54} 1 1 x");
    assert!(d.items.is_empty());
    assert!(d.warnings[0].msg.starts_with("unknown command"));
}

#[test]
fn unknown_style_statement_warns_and_is_ignored() {
    let d = parse("style nope");
    assert_eq!(d.style, None);
    assert!(d.warnings[0].msg.starts_with("unknown style \"nope\"; valid: clean, sketch"), "{:?}", d.warnings);
    assert_eq!(parse("style  sketch ").style.as_deref(), Some("sketch"));
    assert!(parse("style sketch").warnings.is_empty());
    assert!(parse("style").warnings[0].msg.starts_with("unknown style \"\""));
}

#[test]
fn unknown_style_in_options_and_lists() {
    let r = render("t 1 1 x", &Opts { style: Some("nope".into()), ..Opts::default() });
    assert!(r.warnings[0].msg.starts_with("unknown style \"nope\""));
    assert_eq!(r.style, "clean");
    // the list: unknown names are skipped with a warning
    let s = sheet("t 1 1 x", &SheetOpts { styles: Some(vec!["clean".into(), "nope".into(), "dark".into()]), ..SheetOpts::default() });
    assert_eq!(s.warnings.len(), 1);
    assert!(s.warnings[0].msg.starts_with("unknown style \"nope\""));
    assert!(s.svg.contains(">1. clean<") && s.svg.contains(">2. dark<"));
    // none valid: the default style
    let s = sheet("t 1 1 x", &SheetOpts { styles: Some(vec!["x1".into(), "x2".into()]), ..SheetOpts::default() });
    assert_eq!(s.warnings.len(), 2);
    assert_eq!(s.style, "clean");
    let r = render_auto("t 1 1 x", Some("a,b"), None, None);
    assert_eq!(r.warnings.len(), 2);
    // `all` still works
    assert!(render_auto("t 1 1 x", Some("all"), None, None).warnings.is_empty());
}
