//! Decision 21: every item wobbles from its own stream.

use wf_core::{render, Opts};

/// The drawing of all items: the content of the clip group.
fn body(svg: &str) -> String {
    let a = svg.find("<g clip-path=").expect("clip group");
    let a = a + svg[a..].find('>').unwrap() + 1;
    let b = a + svg[a..].find("</g>").unwrap();
    svg[a..b].to_string()
}

fn opts(style: &str, seed: f64) -> Opts {
    Opts { style: Some(style.to_string()), seed: Some(seed), ..Opts::default() }
}

const BASE: &str = "phone\nb 10 10 100 60 One\nbtn 20 80 120 140 Two\ntable 10 150 200 300 A|B\nchart 10 320 200 420\nt 10 440 Hello\ncard 10 460 200 600 Card";

#[test]
fn inserting_an_item_at_the_top_leaves_the_others_identical() {
    let with = BASE.replacen("phone\n", "phone\nb 5 5 50 50 New\n", 1);
    for style in ["sketch", "drawn", "whiteboard", "notebook", "clean"] {
        let a = body(&render(BASE, &opts(style, 7.0)).svg);
        let b = body(&render(&with, &opts(style, 7.0)).svg);
        assert_ne!(a, b);
        assert!(b.contains(&a), "{style}: the other items changed");
    }
}

#[test]
fn removing_an_item_leaves_the_others_identical() {
    let without = BASE.replacen("btn 20 80 120 140 Two\n", "", 1);
    let a = body(&render(&without, &opts("sketch", 7.0)).svg);
    let b = body(&render(BASE, &opts("sketch", 7.0)).svg);
    // the items before and after the removed one are unchanged
    let first = body(&render("phone\nb 10 10 100 60 One", &opts("sketch", 7.0)).svg);
    assert!(a.starts_with(&first) && b.starts_with(&first));
    let tail = body(&render("phone\ntable 10 150 200 300 A|B\nchart 10 320 200 420\nt 10 440 Hello\ncard 10 460 200 600 Card", &opts("sketch", 7.0)).svg);
    assert!(a.ends_with(&tail) && b.ends_with(&tail));
}

#[test]
fn the_seed_changes_all_strokes() {
    let a = body(&render(BASE, &opts("sketch", 1.0)).svg);
    let b = body(&render(BASE, &opts("sketch", 2.0)).svg);
    assert_ne!(a, b);
    // the same seed twice is the same picture
    assert_eq!(a, body(&render(BASE, &opts("sketch", 1.0)).svg));
}

#[test]
fn identical_items_wobble_differently() {
    let r = render("phone\nb 10 10 100 60 X\nb 10 10 100 60 X", &opts("sketch", 7.0));
    let body = body(&r.svg);
    let half = body.len() / 2;
    assert_eq!(body.len() % 2, 0);
    assert_ne!(&body[..half], &body[half..]);
}

#[test]
fn an_item_has_the_same_look_wherever_it_sits_in_the_file() {
    let a = body(&render("phone\nb 10 10 100 60 X\nbtn 20 80 120 140 Y", &opts("drawn", 3.0)).svg);
    let b = body(&render("phone\nbtn 20 80 120 140 Y\nb 10 10 100 60 X", &opts("drawn", 3.0)).svg);
    let x = body(&render("phone\nb 10 10 100 60 X", &opts("drawn", 3.0)).svg);
    let y = body(&render("phone\nbtn 20 80 120 140 Y", &opts("drawn", 3.0)).svg);
    assert_eq!(a, format!("{x}{y}"));
    assert_eq!(b, format!("{y}{x}"));
}
