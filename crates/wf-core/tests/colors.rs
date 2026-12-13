use wf_core::{parse, render, style_by_name, style_names, Opts};

const BOX_OPS: &[&str] = &[
    "b", "i", "o", "av", "p", "l", "a", "btn", "in", "search", "chk", "radio", "tog", "slider", "prog", "list", "card",
    "video", "seg", "sel", "chip", "badge", "modal", "sheet", "toast", "table", "side", "ico", "chart", "kbd", "nav",
    "tabs", "status", "menu", "tip",
];
const POINT_OPS: &[&str] = &["t", "n", "h"];
const COLORS: &[&str] = &["red", "green", "blue", "orange", "gray"];

fn stmt(op: &str, flag: &str) -> String {
    if POINT_OPS.contains(&op) {
        format!("{op} 20 20 Hello {flag}")
    } else {
        format!("{op} 20 20 220 120 Hello {flag}")
    }
}

#[test]
fn colour_flags_parse_on_every_drawable_command() {
    for op in BOX_OPS.iter().chain(POINT_OPS) {
        for col in COLORS {
            let d = parse(&stmt(op, &format!(".{col}")));
            assert!(d.warnings.is_empty(), "{op} .{col}: {:?}", d.warnings);
            assert_eq!(d.items[0].color.as_deref(), Some(*col), "{op}");
            assert_eq!(d.items[0].label, "Hello", "{op}");
        }
    }
}

#[test]
fn colour_flags_warn_on_dim_and_blur() {
    for s in ["dim .red", "blur 3 .blue"] {
        let d = parse(s);
        assert_eq!(d.warnings.len(), 1, "{s}");
        assert!(d.warnings[0].msg.contains("has no effect on"), "{s}");
        assert_eq!(d.items[0].color, None);
    }
}

#[test]
fn leftmost_colour_wins() {
    assert_eq!(parse("t 1 1 x .red .blue").items[0].color.as_deref(), Some("red"));
    assert_eq!(parse("t 1 1 x .gray .green .orange").items[0].color.as_deref(), Some("gray"));
}

#[test]
fn colour_changes_the_svg_in_every_style() {
    for s in style_names() {
        let st = style_by_name(s).unwrap();
        for (i, col) in COLORS.iter().enumerate() {
            let shade = st.colors[i];
            let opts = Opts { style: Some(s.to_string()), ..Opts::default() };
            for op in ["t", "h", "n", "b", "btn", "badge", "prog", "slider", "chart"] {
                let with = render(&stmt(op, &format!(".{col}")), &opts);
                let without = render(&stmt(op, ""), &opts);
                assert!(with.warnings.is_empty(), "{s} {op} .{col}: {:?}", with.warnings);
                assert!(with.svg.contains(shade), "{s} {op} .{col} should draw {shade}");
                // the shade is not already part of the plain drawing
                if !without.svg.contains(shade) {
                    assert_ne!(with.svg, without.svg);
                }
            }
        }
    }
}

#[test]
fn colour_affects_only_its_item() {
    let st = style_by_name("clean").unwrap();
    let r = render("t 5 5 plain; t 5 40 red .red; t 5 80 plain too", &Opts::default());
    let red = st.colors[0];
    assert_eq!(r.svg.matches(red).count(), 1);
}

#[test]
fn colour_replaces_ink_accent_and_strong_only() {
    let st = style_by_name("clean").unwrap();
    let r = render("b 10 10 100 60 Box .f .red", &Opts::default());
    // stroke (ink) and fill (strong) are the shade; the label on the fill is light
    assert!(r.svg.matches(st.colors[0]).count() >= 2, "{}", r.svg);
    // surface, mute and btn_text stay
    let r = render("btn 10 10 100 60 Go .red", &Opts::default());
    assert!(r.svg.contains(st.btn_text));
}

#[test]
fn blocks_style_gets_coloured_fills() {
    let st = style_by_name("blocks").unwrap();
    let r = render("t 5 5 plain .red; prog 5 30 200 50 .p40 .green", &Opts { style: Some("blocks".into()), ..Opts::default() });
    assert!(r.svg.contains(st.colors[0]));
    assert!(r.svg.contains(st.colors[1]));
}

#[test]
fn every_style_accepts_one_file_with_all_colours_without_warnings() {
    let mut src = String::from("phone\n");
    for (i, op) in BOX_OPS.iter().chain(POINT_OPS).enumerate() {
        let line = stmt(op, &format!(".{}", COLORS[i % COLORS.len()]));
        // `ico` takes an icon name as its label: "Hello" would be an unknown icon
        src += &if *op == "ico" { line.replace("Hello", "gear") } else { line };
        src += "\n";
    }
    for s in style_names() {
        let r = render(&src, &Opts { style: Some(s.to_string()), ..Opts::default() });
        assert!(r.warnings.is_empty(), "{s}: {:?}", r.warnings);
    }
}

// ---- contrast rules: no text on a fill of its own colour, tracks stay visible ----

/// The fill of the `<text>` element that draws `label`.
fn text_fill(svg: &str, label: &str, upper: bool) -> String {
    let label = if upper { label.to_uppercase() } else { label.to_string() };
    let end = svg.find(&format!(">{label}</text>")).unwrap_or_else(|| panic!("no text {label}"));
    let start = svg[..end].rfind("<text").unwrap();
    let el = &svg[start..end];
    let a = el.find("fill=\"").unwrap() + 6;
    el[a..a + el[a..].find('"').unwrap()].to_string()
}

fn render_in(src: &str, style: &str) -> String {
    let r = render(src, &Opts { style: Some(style.to_string()), ..Opts::default() });
    assert!(r.warnings.is_empty(), "{style}: {src}: {:?}", r.warnings);
    r.svg
}

/// Text on a coloured fill is `btn_text`, never the shade itself (blocks draws text as bars, so it is skipped).
#[test]
fn text_on_a_coloured_fill_is_light() {
    let cases = [
        ("av 10 10 70 70 IW .red", "IW"),
        ("b 10 10 120 60 Box .f .red", "Box"),
        ("o 10 10 120 60 Disc .f .red", "Disc"),
        ("chip 10 10 120 40 Tag .f .red", "Tag"),
        ("btn 10 10 120 50 Go .red", "Go"),
        ("badge 10 10 60 30 3 .red", "3"),
        ("seg 10 10 220 50 *On|Off .red", "On"),
        ("table 10 10 200 120 Name|Qty .red", "Name"),
        ("side 0 0 200 200 *One|Two .red", "One"),
        ("toast 10 10 200 50 Hi .red", "Hi"),
    ];
    for s in style_names().into_iter().filter(|s| *s != "blocks") {
        let st = style_by_name(s).unwrap();
        for (src, label) in cases {
            let svg = render_in(src, s);
            let fill = text_fill(&svg, label, st.upper);
            assert_eq!(fill, st.btn_text, "{s}: {src}");
            assert_ne!(fill, st.colors[0], "{s}: {src}");
            assert!(svg.contains(st.colors[0]), "{s}: {src} draws no colour");
        }
    }
}

#[test]
fn text_on_the_plain_part_keeps_the_shade() {
    for s in style_names().into_iter().filter(|s| *s != "blocks") {
        let st = style_by_name(s).unwrap();
        let svg = render_in("side 0 0 200 200 *One|Two .red", s);
        assert_eq!(text_fill(&svg, "Two", st.upper), st.colors[0], "{s}");
        let svg = render_in("t 10 10 Hello .red", s);
        assert_eq!(text_fill(&svg, "Hello", st.upper), st.colors[0], "{s}");
    }
}

#[test]
fn tracks_and_backgrounds_keep_their_style_colours() {
    for s in style_names() {
        let st = style_by_name(s).unwrap();
        let shade = st.colors[2];
        // prog: the track is the plain strong colour, the fill is the shade
        let svg = render_in("prog 10 10 200 30 .p30 .blue", s);
        assert_ne!(st.strong, shade, "{s}");
        assert!(svg.contains(&format!("fill=\"{}\"", st.strong)), "{s}: prog track");
        assert!(svg.contains(&format!("fill=\"{shade}\"")), "{s}: prog fill");
        // slider: the track is the mute colour, the filled part the shade
        let svg = render_in("slider 10 10 200 30 .p30 .blue", s);
        assert_ne!(st.mute, shade, "{s}");
        assert!(svg.contains(&format!("stroke=\"{}\"", st.mute)), "{s}: slider track");
        assert!(svg.contains(&format!("stroke=\"{shade}\"")), "{s}: slider fill");
        // tog off: the track keeps the strong colour
        let svg = render_in("tog 10 10 200 40 Label .blue", s);
        assert!(svg.contains(&format!("fill=\"{}\"", st.strong)), "{s}: tog track");
        // tog on: the track is the shade
        let svg = render_in("tog 10 10 200 40 *Label .blue", s);
        assert!(svg.contains(&format!("fill=\"{shade}\"")), "{s}: tog on");
    }
    // blocks: the segmented control background stays, the active segment is the shade
    let st = style_by_name("blocks").unwrap();
    let svg = render_in("seg 10 10 220 50 *On|Off .blue", "blocks");
    assert!(svg.contains(&format!("fill=\"{}\"", st.strong)));
    assert!(svg.contains(&format!("fill=\"{}\"", st.colors[2])));
}

#[test]
fn chart_keeps_a_distinct_highlight_bar() {
    for s in style_names() {
        let st = style_by_name(s).unwrap();
        let shade = st.colors[1];
        let svg = render_in("chart 10 10 220 150 .green", s);
        // exactly one bar (the highlight) has the full colour as fill
        assert_eq!(svg.matches(&format!("fill=\"{shade}\"")).count(), 1, "{s}");
        // the others are a tint, not the plain strong colour
        assert!(!svg.contains(&format!("fill=\"{}\"", st.strong)), "{s}");
    }
}

#[test]
fn z_without_a_number_warns() {
    let d = parse("z");
    assert_eq!(d.warnings.len(), 1);
    assert_eq!(d.warnings[0].msg, "needs a layer number; using 0");
    assert!(parse("z 2").warnings.is_empty());
}
