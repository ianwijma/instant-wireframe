//! Decision 38: no element gets an accent colour by itself. Without a colour flag every colour in
//! the SVG is one of the style's base colours; with `.red` the style's red shade shows up.

use wf_core::{render, style_by_name, style_names, Opts};

const USES: &[&str] = &[
    "btn 20 20 220 70 Go",
    "btn 20 20 220 70 Go .s",
    "badge 20 20 50 42 3",
    "chk 20 20 220 50 Option .on",
    "radio 20 20 220 50 Option .on",
    "tog 20 20 220 50 Option .on",
    "slider 20 20 220 50 .p40",
    "prog 20 20 220 40 .p60",
    "chart 20 20 220 120 .n5",
    "seg 20 20 320 64 Day | *Week | Month",
    "side 0 0 200 300 Home | *Reports | Admin",
    "tabs 0 0 300 60 Home | *Search | Me",
    "modal 20 20 320 200 Delete? | Sure? | Cancel | *Delete",
    "nav 20 20 320 72 Title | Back | Edit",
    "n 20 20 A note",
    "a 20 20 200 80 .n",
    "menu 20 20 180 160 Profile | *Settings | - | Sign out",
];

/// Lower-case `#rrggbb` for a `#rgb` or `#rrggbb` colour.
fn norm(h: &str) -> String {
    let h = h.to_lowercase();
    if h.len() == 4 {
        let b: Vec<char> = h.chars().skip(1).collect();
        format!("#{0}{0}{1}{1}{2}{2}", b[0], b[1], b[2])
    } else {
        h
    }
}

/// Every `#hex` value that follows `fill=`, `stroke=`, `color=` or `stop-color=` and similar.
fn svg_colours(svg: &str) -> Vec<String> {
    let mut out = Vec::new();
    for attr in ["fill=\"", "stroke=\"", "color=\""] {
        let mut rest = svg;
        while let Some(i) = rest.find(attr) {
            rest = &rest[i + attr.len()..];
            let end = rest.find('"').unwrap_or(rest.len());
            let v = &rest[..end];
            if v.starts_with('#') {
                out.push(norm(v));
            }
        }
    }
    out
}

#[test]
fn no_element_has_an_accent_colour_of_its_own() {
    for s in style_names() {
        let st = style_by_name(s).unwrap();
        let mut base: Vec<String> = [st.bg, st.surface, st.ink, st.strong, st.mute, st.accent, st.btn_text, "#000", "#000000"]
            .iter()
            .map(|c| norm(c))
            .collect();
        if let Some(g) = st.grid {
            base.push(norm(g.color));
        }
        if st.dims {
            base.push(norm(st.marks));
        }
        let opts = Opts { style: Some(s.to_string()), ..Opts::default() };
        for u in USES {
            let r = render(u, &opts);
            assert!(r.warnings.is_empty(), "{s} `{u}`: {:?}", r.warnings);
            for c in svg_colours(&r.svg) {
                assert!(base.contains(&c), "{s} `{u}` draws {c}, not a base colour");
            }
            // the flag colour is the only way to get colour
            let flagged = render(&format!("{u} .red"), &opts);
            assert!(flagged.svg.to_lowercase().contains(&norm(st.colors[0])), "{s} `{u} .red` should draw {}", st.colors[0]);
        }
    }
}
