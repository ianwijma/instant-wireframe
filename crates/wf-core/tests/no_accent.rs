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
    "tip 20 20 160 60 Save your work",
    "ico 20 20 60 60 gear",
    "ico 20 20 60 60",
    "list 20 20 300 190 Inbox | *Sent | Drafts",
    "table 20 20 300 160 Name | Role | Team .n3",
];

/// `fg` mixed over `bg` with weight `a`, as the renderer does for the tint of a coloured chart.
fn blend(fg: &str, bg: &str, a: f64) -> String {
    let p = |s: &str, i: usize| f64::from(u8::from_str_radix(&norm(s)[1 + i * 2..3 + i * 2], 16).unwrap());
    let m = |i: usize| (p(fg, i) * a + p(bg, i) * (1.0 - a)).round() as u8;
    format!("#{:02x}{:02x}{:02x}", m(0), m(1), m(2))
}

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
        // the accent role is a base colour, so nothing is blue (or any other hue) by itself;
        // `blocks` keeps its documented neutral grey
        let mut roles: Vec<String> = [st.ink, st.strong, st.mute, st.bg, st.surface].iter().map(|c| norm(c)).collect();
        if st.blocks {
            roles.push(norm("#6b7280"));
        }
        assert!(roles.contains(&norm(st.accent)), "{s}: accent {} is not one of the style's base colours", st.accent);
        let mut base: Vec<String> = [st.bg, st.surface, st.ink, st.strong, st.mute, st.accent, st.btn_text, "#000", "#000000"]
            .iter()
            .map(|c| norm(c))
            .collect();
        base.push(norm(&st.sel()));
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
            // and nothing else leaves the base set but that shade (and the chart's 40 % tint of it)
            let mut allowed = base.clone();
            allowed.push(norm(st.colors[0]));
            allowed.push(blend(st.colors[0], st.bg, 0.4));
            for c in svg_colours(&flagged.svg) {
                assert!(allowed.contains(&c), "{s} `{u} .red` draws {c}, neither a base colour nor {}", st.colors[0]);
            }
        }
    }
}
