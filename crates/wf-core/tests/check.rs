use wf_core::{check, layout, parse, render, Kind, Opts, Report};

fn run(src: &str) -> Report {
    check(&parse(src), "clean", None)
}

fn kinds(r: &Report, k: Kind) -> Vec<(usize, Option<usize>)> {
    r.findings.iter().filter(|f| f.kind == k).map(|f| (f.line, f.other_line)).collect()
}

fn none(r: &Report) {
    assert!(r.findings.is_empty(), "unexpected findings: {:?}", r.findings);
}

// ---- overlap ---------------------------------------------------------------

#[test]
fn overlap_is_reported_at_the_later_statement() {
    let r = run("b 10 10 100 100 A\nb 50 50 150 150 B");
    assert_eq!(kinds(&r, Kind::Overlap), vec![(2, Some(1))]);
    assert_eq!(r.findings[0].msg, "b \"B\" overlaps b \"A\"");
    assert!(r.human().contains("overlap: b \"B\" overlaps b \"A\"\n --> <input>:2:1\n"), "{}", r.human());
    assert!(r.human().contains("^ overlaps `b` at line 1\n"), "{}", r.human());
    assert_eq!(r.exit_code(), 4);
}

#[test]
fn overlap_scan_cap_is_reported_as_a_warning() {
    // nested boxes: every pair intersects but none is a finding, so only the pair cap stops the scan
    let n = 140; // n*(n-1)/2 = 9730 pairs, over MAX_PAIRS
    let src: String = (0..n).map(|i| format!("b {} {} {} {}; ", i, i, 380 - i, 380 - i)).collect();
    let r = run(&src);
    none(&r);
    let msg = format!("check: overlap scan stopped after {} pairs; later overlaps are not listed", wf_core::MAX_PAIRS);
    assert!(r.warnings.iter().any(|w| w.msg == msg), "{:?}", r.warnings);
    assert!(r.human().contains(&msg));
    assert!(r.json().contains("overlap scan stopped"));
    assert_eq!(r.exit_code(), 3);
    // a small document has no such warning
    assert!(run("b 0 0 200 200; b 10 10 50 50").warnings.is_empty());
}

#[test]
fn containment_and_touching_edges_are_not_overlaps() {
    none(&run("b 0 0 200 200; b 10 10 50 50"));
    none(&run("b 10 10 50 50; b 0 0 200 200"));
    none(&run("b 0 0 100 100; b 100 0 200 100"));
    // sharing an edge while inside
    none(&run("b 0 0 200 200; b 0 0 100 100"));
}

#[test]
fn items_on_different_layers_do_not_overlap() {
    let r = run("b 10 10 100 100 A\nb 50 50 150 150 B .z1");
    none(&r);
    none(&run("z 2\nb 10 10 100 100 A\nz 0\nb 50 50 150 150 B"));
    // same layer, also set by `.zN` on both: still an overlap
    let r = run("b 10 10 100 100 A .z1\nb 50 50 150 150 B .z1");
    assert_eq!(kinds(&r, Kind::Overlap), vec![(2, Some(1))]);
}

#[test]
fn missing_glyph_warnings_need_a_glyph_lookup() {
    let src = "btn 10 10 200 50 Go ☃☃\nt 10 100 hi ☃";
    assert!(run(src).warnings.is_empty());
    let g = |t: &str, _f: &str, _b: bool| ("F".to_string(), t.chars().filter(|c| *c == '☃').take(1).collect::<Vec<_>>());
    let r = wf_core::check_with(&parse(src), "clean", None, Some(&g));
    let w: Vec<(usize, &str)> = r.warnings.iter().map(|w| (w.line, w.msg.as_str())).collect();
    let m = "no glyph for \"☃\" (U+2603) in font \"F\"; it is not drawn";
    assert_eq!(w, vec![(1, m), (2, m)]);
    // text drawn as bars has no glyphs to miss
    assert!(wf_core::check_with(&parse(src), "blocks", None, Some(&g)).warnings.is_empty());
}

#[test]
fn lines_arrows_and_text_never_overlap() {
    none(&run("b 10 10 100 100 A; l 0 50 200 50; a 50 0 50 200; t 20 20 hello"));
}

#[test]
fn overlay_items_do_not_overlap() {
    // the modal is an overlay by itself
    none(&run("b 10 10 380 700 A; dim; modal Hi | there | OK"));
    // everything painted after a dim is an overlay
    none(&run("dim; b 10 10 200 200; b 100 100 300 300"));
    // before the dim they are not
    let r = run("b 10 10 200 200; b 100 100 300 300; dim");
    assert_eq!(kinds(&r, Kind::Overlap).len(), 1);
    // blur counts the same
    none(&run("blur 3; b 10 10 200 200; b 100 100 300 300"));
}

#[test]
fn docked_bars_do_not_overlap_each_other() {
    // on a small canvas the bars stack into each other (and out of the canvas)
    let r = run("s 100 300; nav A; kbd; tabs a|b");
    assert!(kinds(&r, Kind::Overlap).is_empty());
    assert!(kinds(&r, Kind::Hidden).is_empty());
    assert!(!kinds(&r, Kind::Outside).is_empty());
}

// ---- hidden ----------------------------------------------------------------

#[test]
fn bar_painted_later_hides_an_item_under_it() {
    let r = run("b 10 10 100 40 X\nnav Title");
    assert_eq!(kinds(&r, Kind::Hidden), vec![(1, Some(2))]);
    assert!(r.human().contains("hidden: b \"X\" is 100% hidden under nav\n --> <input>:1:1\n"), "{}", r.human());
    assert!(r.human().contains("^ hidden behind `nav` at line 2\n"), "{}", r.human());
}

#[test]
fn bar_painted_earlier_or_behind_a_card_hides_nothing() {
    // the bar is below the item
    none(&run("nav Title; b 10 10 100 40 X"));
    // a card that holds the bar is not hidden by it
    none(&run("b 0 0 390 844 Card; nav Title"));
    // the bar is lower than the item
    none(&run("b 10 600 100 700 X; nav Title"));
}

#[test]
fn partly_covered_item_is_hidden_with_its_share_and_not_an_overlap() {
    // 10 of 100 px are under the bar (0..52)
    let r = run("b 10 42 100 142 X\nnav Title");
    assert_eq!(kinds(&r, Kind::Hidden), vec![(1, Some(2))]);
    assert!(r.findings[0].msg.contains("10% hidden under nav"), "{}", r.findings[0].msg);
    assert!(kinds(&r, Kind::Overlap).is_empty());
}

// ---- outside ---------------------------------------------------------------

#[test]
fn outside_says_partly_or_fully() {
    let r = run("b 300 10 450 100 A\nb 500 10 600 100 B\nl -10 10 100 10\nb 10 10 100 100 C");
    assert_eq!(kinds(&r, Kind::Outside), vec![(1, None), (2, None), (3, None)]);
    assert!(r.findings[0].msg.contains("partly outside"));
    assert!(r.findings[1].msg.contains("fully outside"));
    assert!(r.findings[2].msg.contains("partly outside"));
}

#[test]
fn inside_the_canvas_is_fine() {
    none(&run("b 0 0 390 844; t 10 10 hi; l 0 0 390 844; sheet Menu"));
}

// ---- text-overflow ---------------------------------------------------------

#[test]
fn long_label_overflows_its_button() {
    let r = run("btn 10 10 60 40 A very long button label here\nbtn 10 60 200 90 OK");
    assert_eq!(kinds(&r, Kind::TextOverflow), vec![(1, None)]);
    assert!(r.findings[0].msg.starts_with("btn \"A very"), "{}", r.findings[0].msg);
    assert_eq!(r.width_method, "estimate");
}

#[test]
fn parts_are_checked_one_by_one_against_their_cell() {
    let r = run("seg 10 10 110 40 *Alpha|Beta|Gamma");
    assert!(!kinds(&r, Kind::TextOverflow).is_empty());
    assert!(r.findings[0].msg.contains("seg part"));
    none(&run("seg 10 10 310 40 *Alpha|Beta|Gamma"));
}

#[test]
fn point_text_past_the_right_edge_overflows() {
    let r = run("t 380 10 Hello world\nt 10 10 Hello world");
    assert_eq!(kinds(&r, Kind::TextOverflow), vec![(1, None)]);
}

#[test]
fn measure_replaces_the_estimate() {
    let doc = parse("btn 10 10 200 40 OK");
    // a font that makes every character 100 px wide
    let wide = |t: &str, _f: &str, _s: f64, _b: bool| t.chars().count() as f64 * 100.0;
    let r = check(&doc, "clean", Some(&wide));
    assert_eq!(r.width_method, "glyphs");
    assert_eq!(kinds(&r, Kind::TextOverflow), vec![(1, None)]);
    // and one that makes them nothing
    let thin = |_: &str, _: &str, _: f64, _: bool| 0.0;
    none(&check(&parse("btn 10 10 100 40 A very long label"), "clean", Some(&thin)));
}

// ---- warnings, summary, exit codes -----------------------------------------

#[test]
fn warnings_carry_their_line() {
    let r = run("t 1 1 a\nfoo bar\nt 2 2 b");
    assert_eq!(r.warnings.len(), 1);
    assert_eq!(r.warnings[0].line, 2);
    assert_eq!(r.warnings[0].stmt, "foo bar");
    assert!(r.human().contains("warning: unknown command \"foo\"\n --> <input>:2:1\n"), "{}", r.human());
    assert_eq!(r.summary.warnings, 1);
}

#[test]
fn exit_codes() {
    assert_eq!(run("t 10 10 hi").exit_code(), 0);
    assert_eq!(run("foo").exit_code(), 3);
    assert_eq!(run("foo; b 0 0 100 100; b 50 50 150 150").exit_code(), 4);
}

#[test]
fn summary_line_format() {
    let r = run("b 10 10 100 100 A; b 50 50 150 150 B; b 500 0 600 50");
    let last = r.human().lines().last().unwrap().to_string();
    assert_eq!(last, "check: 2 findings (1 overlap, 1 outside, 0 text-overflow, 0 hidden), 0 warnings, 3 items, width: estimate");
}

#[test]
fn items_list_format() {
    let r = run("t 10 10 hi\nbtn 16 700 374 748 Save");
    let t = r.items_text();
    assert!(t.contains("line 2 btn [16,700,374,748] z0 docked=no\n"), "{}", t);
}

// ---- json ------------------------------------------------------------------

/// A minimal strict JSON validator (test only): true when `s` is exactly one value.
fn valid_json(s: &str) -> bool {
    fn ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && matches!(b[*i], b' ' | b'\n' | b'\r' | b'\t') {
            *i += 1;
        }
    }
    fn string(b: &[u8], i: &mut usize) -> bool {
        if b.get(*i) != Some(&b'"') {
            return false;
        }
        *i += 1;
        while *i < b.len() {
            match b[*i] {
                b'"' => {
                    *i += 1;
                    return true;
                }
                b'\\' => {
                    match b.get(*i + 1) {
                        Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => *i += 2,
                        Some(b'u') => {
                            if b.len() < *i + 6 || !b[*i + 2..*i + 6].iter().all(|c| c.is_ascii_hexdigit()) {
                                return false;
                            }
                            *i += 6;
                        }
                        _ => return false,
                    }
                }
                c if c < 0x20 => return false,
                _ => *i += 1,
            }
        }
        false
    }
    fn value(b: &[u8], i: &mut usize) -> bool {
        ws(b, i);
        match b.get(*i) {
            Some(b'{') => {
                *i += 1;
                ws(b, i);
                if b.get(*i) == Some(&b'}') {
                    *i += 1;
                    return true;
                }
                loop {
                    ws(b, i);
                    if !string(b, i) {
                        return false;
                    }
                    ws(b, i);
                    if b.get(*i) != Some(&b':') {
                        return false;
                    }
                    *i += 1;
                    if !value(b, i) {
                        return false;
                    }
                    ws(b, i);
                    match b.get(*i) {
                        Some(b',') => *i += 1,
                        Some(b'}') => {
                            *i += 1;
                            return true;
                        }
                        _ => return false,
                    }
                }
            }
            Some(b'[') => {
                *i += 1;
                ws(b, i);
                if b.get(*i) == Some(&b']') {
                    *i += 1;
                    return true;
                }
                loop {
                    if !value(b, i) {
                        return false;
                    }
                    ws(b, i);
                    match b.get(*i) {
                        Some(b',') => *i += 1,
                        Some(b']') => {
                            *i += 1;
                            return true;
                        }
                        _ => return false,
                    }
                }
            }
            Some(b'"') => string(b, i),
            Some(b't') if b[*i..].starts_with(b"true") => {
                *i += 4;
                true
            }
            Some(b'f') if b[*i..].starts_with(b"false") => {
                *i += 5;
                true
            }
            Some(b'n') if b[*i..].starts_with(b"null") => {
                *i += 4;
                true
            }
            Some(c) if *c == b'-' || c.is_ascii_digit() => {
                let st = *i;
                *i += 1;
                while *i < b.len() && (b[*i].is_ascii_digit() || matches!(b[*i], b'.' | b'e' | b'E' | b'+' | b'-')) {
                    *i += 1;
                }
                std::str::from_utf8(&b[st..*i]).ok().and_then(|t| t.parse::<f64>().ok()).is_some()
            }
            _ => false,
        }
    }
    let b = s.as_bytes();
    let mut i = 0;
    if !value(b, &mut i) {
        return false;
    }
    ws(b, &mut i);
    i == b.len()
}

#[test]
fn the_json_validator_itself_works() {
    assert!(valid_json(r#"{"a":[1,-2.5,"x\n\u00e9",true,null]}"#));
    assert!(!valid_json("{\"a\":\"x\ny\"}"));
    assert!(!valid_json(r#"{"a":"\q"}"#));
    assert!(!valid_json(r#"{"a":1,}"#));
}

#[test]
fn json_output_is_valid_with_hostile_text() {
    // quotes, backslashes, a tab and a control char in labels, statements and warnings
    let src = "t 5 5 say \\\"hi\\\" C:\\temp\t\u{1}x\nbtn 10 10 20 20 \"quoted\" label that is long\nwhat \"is\" this\\\nb 0 0 100 100 A; b 50 50 150 150 B <&>";
    let r = run(src);
    let j = r.json();
    assert!(valid_json(&j), "{}", j);
    assert!(j.starts_with("{\"version\":1,\"style\":\"clean\",\"canvas\":{\"w\":390,\"h\":844},\"width_method\":\"estimate\""));
    assert!(j.contains("\"other_line\":null"));
    assert!(j.contains("\"overlap\""));
    // an empty report is valid too
    assert!(valid_json(&run("").json()));
}

// ---- layout ----------------------------------------------------------------

#[test]
fn docked_rects_match_what_render_draws() {
    let src = "status\nnav Title\ntabs a|b\nkbd";
    let doc = parse(src);
    let lay = layout(&doc, "clean");
    let rects: Vec<(String, [f64; 4], bool)> = lay.entries.iter().map(|e| (e.op.clone(), e.rect, e.docked)).collect();
    assert_eq!(rects[0], ("status".to_string(), [0.0, 0.0, 390.0, 44.0], true));
    assert_eq!(rects[1], ("nav".to_string(), [0.0, 44.0, 390.0, 96.0], true));
    assert_eq!(rects[2], ("tabs".to_string(), [0.0, 772.0, 390.0, 844.0], true));
    assert_eq!(rects[3], ("kbd".to_string(), [0.0, 512.0, 390.0, 772.0], true));
    let svg = render(src, &Opts::default()).svg;
    for frag in [
        "<rect x=\"0\" y=\"44\" width=\"390\" height=\"52\"",
        "<rect x=\"0\" y=\"772\" width=\"390\" height=\"72\"",
        "<rect x=\"0\" y=\"512\" width=\"390\" height=\"260\"",
    ] {
        assert!(svg.contains(frag), "missing {} in {}", frag, svg);
    }
}

#[test]
fn layout_flags_and_paint_order() {
    let doc = parse("b 0 0 10 10 .z2; t 5 5 hi; dim; b 0 0 10 10 A; toast Saved");
    let lay = layout(&doc, "clean");
    let ops: Vec<&str> = lay.entries.iter().map(|e| e.op.as_str()).collect();
    assert_eq!(ops, vec!["t", "dim", "b", "toast", "b"]);
    let overlay: Vec<bool> = lay.entries.iter().map(|e| e.overlay).collect();
    // `t` is first (layer 0, source order), dim and everything after it overlay; b .z2 is last
    assert_eq!(overlay, vec![false, true, true, true, true]);
    // a swapped box is normalised, a line keeps its bounding box
    let lay = layout(&parse("b 100 100 10 10; l 50 60 10 20"), "clean");
    assert_eq!(lay.entries[0].rect, [10.0, 10.0, 100.0, 100.0]);
    assert_eq!(lay.entries[1].rect, [10.0, 20.0, 50.0, 60.0]);
    assert_eq!(lay.entries[1].geom, [50.0, 60.0, 10.0, 20.0]);
}

#[test]
fn missing_numbers_are_skipped_with_a_warning() {
    let r = run("b 10 10\nt 5");
    assert!(r.items.is_empty());
    assert_eq!(r.warnings.iter().map(|w| w.line).collect::<Vec<_>>(), vec![1, 2]);
}
