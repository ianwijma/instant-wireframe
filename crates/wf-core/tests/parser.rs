use wf_core::{f1, parse, render, Mulberry, Opts};

#[test]
fn sizes_and_presets() {
    let d = parse("320x480");
    assert_eq!((d.w, d.h), (320.0, 480.0));
    let d = parse("tablet");
    assert_eq!((d.w, d.h), (820.0, 1180.0));
    let d = parse("s 100 200; g 10 20");
    assert_eq!((d.w, d.h, d.gx, d.gy), (100.0, 200.0, 10.0, 20.0));
    assert_eq!(parse("phone").w, 390.0);
}

#[test]
fn aliases_and_numbers() {
    let d = parse("box 1 2 3 4 Hi; button 1,2,3,4 Go; text 5 6 Yo");
    assert_eq!(d.items[0].op, "b");
    assert_eq!(d.items[0].nums, vec![1.0, 2.0, 3.0, 4.0]);
    assert_eq!(d.items[1].op, "btn");
    assert_eq!(d.items[1].nums.len(), 4);
    assert_eq!(d.items[2].op, "t");
    assert_eq!(d.items[2].label, "Yo");
    assert!(d.warnings.is_empty());
}

#[test]
fn flags() {
    let d = parse("slider 0 0 100 20 .p30 .z3");
    let it = &d.items[0];
    assert_eq!(it.pct, Some(30.0));
    assert_eq!(it.z, 3.0);
    assert!(d.warnings.is_empty(), "{:?}", d.warnings);
    let d = parse("btn 0 0 100 20 Go .s .r8");
    let it = &d.items[0];
    assert!(it.has("s"));
    assert_eq!(it.rad, Some(8.0));
    assert_eq!(it.label, "Go");
    assert!(d.warnings.is_empty(), "{:?}", d.warnings);
}

#[test]
fn docking() {
    let d = parse("nav A|B|C");
    assert!(d.items[0].nums.is_empty());
    assert_eq!(d.items[0].label, "A|B|C");
    assert!(d.warnings.is_empty());
    let r = render("phone; nav Inbox; tabs *A|B; modal T|S|Ok", &Opts::default());
    assert!(r.warnings.is_empty());
}

#[test]
fn warnings() {
    let d = parse("foo bar; t 5; b 1 2 3");
    assert_eq!(d.warnings.len(), 2);
    assert_eq!(d.warnings[0].to_string(), "line 1: \"foo bar\": unknown command \"foo\"");
    assert_eq!(d.warnings[1].to_string(), "line 1: \"t 5\": needs x y");
    let r = render("b 1 2 3", &Opts::default());
    assert_eq!(r.warnings.len(), 1);
    assert_eq!(r.warnings[0].to_string(), "line 1: \"b 1 2 3\": needs x1 y1 x2 y2");
    let r = render("phone\n\nfoo", &Opts::default());
    assert_eq!(r.warnings[0].line, 3);
}

#[test]
fn comments_quotes_separators() {
    let d = parse("# hi\nt 1 2 \"a;b # c\" ; t 3 4 x # tail\n");
    assert_eq!(d.items.len(), 2);
    assert_eq!(d.items[0].label, "a;b # c");
    assert_eq!(d.items[1].label, "x");
}

#[test]
fn z_order() {
    let d = parse("t 1 1 a .z2; z 1; t 2 2 b; t 3 3 c");
    assert_eq!(d.items[0].z, 2.0);
    assert_eq!(d.items[1].z, 1.0);
    let svg = render("t 1 1 a .z2; z 1; t 2 2 b; t 3 3 c", &Opts::default()).svg;
    let (a, b, c) = (svg.find(">a<").unwrap(), svg.find(">b<").unwrap(), svg.find(">c<").unwrap());
    assert!(b < c && c < a);
}

#[test]
fn rounding_and_prng() {
    // rounding is half up; the PRNG is deterministic for a seed
    assert_eq!(f1(-0.25), -0.2); // half up, not away from zero
    assert_eq!(f1(0.25), 0.3);
    let svg = render("t 10 10 x", &Opts::default()).svg;
    assert!(svg.contains("width=\"430\"") && !svg.contains("430.0"));
    let mut m = Mulberry::new(7);
    let first = m.next_f64();
    assert!((0.0..1.0).contains(&first));
    assert_eq!(Mulberry::new(7).next_f64(), first);
}
