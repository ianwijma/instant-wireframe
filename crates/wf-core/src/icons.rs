//! The named icons of `ico`: simple line art in a 24 x 24 box (Feather-like).
//! Arcs are short polylines. The renderer scales and draws the primitives.

use std::f64::consts::PI;

/// One stroke of a glyph, in the 24 x 24 unit box.
pub(crate) enum P {
    /// open polyline
    Line(Vec<(f64, f64)>),
    /// closed polyline
    Poly(Vec<(f64, f64)>),
    /// circle: centre x, y, radius
    Circle(f64, f64, f64),
    /// filled dot: centre x, y, radius
    Dot(f64, f64, f64),
    /// rounded rect: x1, y1, x2, y2, radius
    Rect(f64, f64, f64, f64, f64),
}

/// The known names, in the order they are listed in warnings.
pub(crate) const NAMES: [&str; 24] = [
    "gear", "home", "user", "plus", "search", "bell", "menu", "close", "check", "more", "chevron", "arrow", "folder", "file", "trash", "edit", "star", "heart", "mail",
    "calendar", "lock", "download", "link", "info",
];

/// Points of an arc around (cx, cy), from angle `a0` to `a1` in degrees (screen angles:
/// 0 = right, 90 = down), including both ends.
fn arc(cx: f64, cy: f64, r: f64, a0: f64, a1: f64) -> Vec<(f64, f64)> {
    let n = ((a1 - a0).abs() / 15.0).ceil().max(2.0) as usize;
    (0..=n)
        .map(|i| {
            let a = (a0 + (a1 - a0) * i as f64 / n as f64) * PI / 180.0;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

fn join(parts: Vec<Vec<(f64, f64)>>) -> Vec<(f64, f64)> {
    parts.into_iter().flatten().collect()
}

fn gear() -> Vec<P> {
    // eight teeth: each is a trapezoid between the inner and the outer radius
    let (ri, ro) = (7.6, 10.4);
    let mut pts = Vec::new();
    for i in 0..8 {
        let a = i as f64 * 45.0;
        for (r, d) in [(ri, -17.0), (ro, -10.0), (ro, 10.0), (ri, 17.0)] {
            let t = (a + d) * PI / 180.0;
            pts.push((12.0 + r * t.cos(), 12.0 + r * t.sin()));
        }
    }
    vec![P::Poly(pts), P::Circle(12.0, 12.0, 3.4)]
}

fn heart() -> Vec<P> {
    let mut pts = vec![(12.0, 21.2), (3.5, 12.5)];
    pts.extend(arc(7.5, 8.5, 5.66, 135.0, 322.6));
    pts.extend(arc(16.5, 8.5, 5.66, 217.4, 405.0));
    pts.push((12.0, 21.2));
    vec![P::Poly(pts)]
}

/// The strokes of `name` (lower case), or None for an unknown name.
pub(crate) fn glyph(name: &str) -> Option<Vec<P>> {
    let v = |a: &[(f64, f64)]| a.to_vec();
    Some(match name {
        "gear" => gear(),
        "home" => vec![P::Poly(v(&[(3.0, 9.5), (12.0, 2.5), (21.0, 9.5), (21.0, 21.5), (3.0, 21.5)])), P::Line(v(&[(9.0, 21.5), (9.0, 13.0), (15.0, 13.0), (15.0, 21.5)]))],
        "user" => vec![
            P::Circle(12.0, 7.0, 4.0),
            P::Line(join(vec![vec![(4.0, 21.0), (4.0, 19.0)], arc(8.0, 19.0, 4.0, 180.0, 270.0), arc(16.0, 19.0, 4.0, 270.0, 360.0), vec![(20.0, 21.0)]])),
        ],
        "plus" => vec![P::Line(v(&[(12.0, 5.0), (12.0, 19.0)])), P::Line(v(&[(5.0, 12.0), (19.0, 12.0)]))],
        "search" => vec![P::Circle(10.5, 10.5, 7.5), P::Line(v(&[(16.0, 16.0), (21.5, 21.5)]))],
        "bell" => vec![
            P::Poly(join(vec![arc(12.0, 8.0, 6.0, 180.0, 360.0), vec![(18.0, 13.0), (21.0, 17.0), (3.0, 17.0), (6.0, 13.0)]])),
            P::Line(arc(12.0, 19.0, 2.4, 130.0, 50.0)),
        ],
        "menu" => vec![
            P::Line(v(&[(3.0, 6.0), (21.0, 6.0)])),
            P::Line(v(&[(3.0, 12.0), (21.0, 12.0)])),
            P::Line(v(&[(3.0, 18.0), (21.0, 18.0)])),
        ],
        "close" => vec![P::Line(v(&[(6.0, 6.0), (18.0, 18.0)])), P::Line(v(&[(18.0, 6.0), (6.0, 18.0)]))],
        "check" => vec![P::Line(v(&[(4.0, 12.5), (9.5, 18.0), (20.0, 6.5)]))],
        "more" => vec![P::Dot(5.0, 12.0, 1.6), P::Dot(12.0, 12.0, 1.6), P::Dot(19.0, 12.0, 1.6)],
        "chevron" => vec![P::Line(v(&[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)]))],
        "arrow" => vec![P::Line(v(&[(4.0, 12.0), (20.0, 12.0)])), P::Line(v(&[(13.0, 5.0), (20.0, 12.0), (13.0, 19.0)]))],
        "folder" => vec![P::Poly(v(&[(2.5, 4.5), (9.0, 4.5), (11.5, 7.5), (21.5, 7.5), (21.5, 20.0), (2.5, 20.0)]))],
        "file" => vec![
            P::Poly(v(&[(5.0, 2.5), (14.0, 2.5), (19.5, 8.0), (19.5, 21.5), (5.0, 21.5)])),
            P::Line(v(&[(14.0, 2.5), (14.0, 8.0), (19.5, 8.0)])),
            P::Line(v(&[(8.5, 13.0), (16.0, 13.0)])),
            P::Line(v(&[(8.5, 17.0), (16.0, 17.0)])),
        ],
        "trash" => vec![
            P::Line(v(&[(3.0, 6.0), (21.0, 6.0)])),
            P::Line(v(&[(5.5, 6.0), (5.5, 20.0), (7.5, 22.0), (16.5, 22.0), (18.5, 20.0), (18.5, 6.0)])),
            P::Line(v(&[(8.5, 6.0), (8.5, 4.0), (10.0, 2.5), (14.0, 2.5), (15.5, 4.0), (15.5, 6.0)])),
            P::Line(v(&[(10.0, 10.5), (10.0, 17.5)])),
            P::Line(v(&[(14.0, 10.5), (14.0, 17.5)])),
        ],
        "edit" => vec![P::Poly(v(&[(16.5, 3.0), (21.0, 7.5), (8.0, 20.5), (2.5, 21.5), (3.5, 16.0)])), P::Line(v(&[(13.5, 6.0), (18.0, 10.5)]))],
        "star" => vec![P::Poly(v(&[
            (12.0, 2.5),
            (15.1, 8.5),
            (21.8, 9.5),
            (16.9, 14.2),
            (18.1, 20.8),
            (12.0, 17.7),
            (5.9, 20.8),
            (7.1, 14.2),
            (2.2, 9.5),
            (8.9, 8.5),
        ]))],
        "heart" => heart(),
        "mail" => vec![P::Rect(2.5, 4.5, 21.5, 19.5, 2.0), P::Line(v(&[(2.5, 7.0), (12.0, 13.5), (21.5, 7.0)]))],
        "calendar" => vec![
            P::Rect(3.0, 4.5, 21.0, 21.5, 2.0),
            P::Line(v(&[(8.0, 2.5), (8.0, 6.5)])),
            P::Line(v(&[(16.0, 2.5), (16.0, 6.5)])),
            P::Line(v(&[(3.0, 10.0), (21.0, 10.0)])),
        ],
        "lock" => vec![
            P::Rect(4.5, 11.0, 19.5, 21.5, 2.0),
            P::Line(join(vec![vec![(8.0, 11.0), (8.0, 7.5)], arc(12.0, 7.5, 4.0, 180.0, 360.0), vec![(16.0, 11.0)]])),
        ],
        "download" => vec![
            P::Line(v(&[(3.0, 15.0), (3.0, 21.0), (21.0, 21.0), (21.0, 15.0)])),
            P::Line(v(&[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)])),
            P::Line(v(&[(12.0, 15.0), (12.0, 3.0)])),
        ],
        "link" => vec![
            P::Line(join(vec![vec![(15.0, 7.0), (18.0, 7.0)], arc(18.0, 12.0, 5.0, 270.0, 450.0), vec![(15.0, 17.0)]])),
            P::Line(join(vec![vec![(9.0, 7.0), (6.0, 7.0)], arc(6.0, 12.0, 5.0, 270.0, 90.0), vec![(9.0, 17.0)]])),
            P::Line(v(&[(8.0, 12.0), (16.0, 12.0)])),
        ],
        "info" => vec![P::Circle(12.0, 12.0, 10.0), P::Line(v(&[(12.0, 17.0), (12.0, 11.5)])), P::Dot(12.0, 7.6, 1.2)],
        _ => return None,
    })
}
