use wf_core::{render, sheet, style_names, Opts, SheetOpts};

fn examples() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples");
    let mut v = vec![];
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "wf") {
            v.push((p.display().to_string(), std::fs::read_to_string(&p).unwrap()));
        }
    }
    assert!(!v.is_empty());
    v
}

#[test]
fn every_example_every_style_no_warnings() {
    for (path, src) in examples() {
        for s in style_names() {
            let r = render(&src, &Opts { style: Some(s.to_string()), ..Opts::default() });
            assert!(r.warnings.is_empty(), "{path} {s}: {:?}", r.warnings);
            assert!(r.svg.starts_with("<svg ") && r.svg.ends_with("</svg>"));
        }
        let sh = sheet(&src, &SheetOpts::default());
        assert!(sh.warnings.is_empty(), "{path} sheet: {:?}", sh.warnings);
    }
}

#[cfg(feature = "png")]
#[test]
fn one_png_per_style() {
    let fonts = wf_core::FontSet::new();
    let (_, src) = &examples()[0];
    for s in style_names() {
        let r = render(src, &Opts { style: Some(s.to_string()), ..Opts::default() });
        let png = wf_core::render_png(&r.svg, 0.5, &fonts).unwrap_or_else(|e| panic!("{s}: {e}"));
        assert_eq!(&png[..4], b"\x89PNG");
    }
}
