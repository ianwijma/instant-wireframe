//! Style table: the shared base values and the built-in styles.

pub const SANS: &str = "Inter, 'Liberation Sans', Arial, sans-serif";
pub const MONO: &str = "'Share Tech Mono', 'DejaVu Sans Mono', monospace";

#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub dots: bool,
    pub step: f64,
    pub color: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub bg: &'static str,
    pub surface: &'static str,
    pub ink: &'static str,
    pub sw: f64,
    pub strong: &'static str,
    pub mute: &'static str,
    /// Fill/stroke of primary and selected elements; always a base colour.
    pub accent: &'static str,
    /// Colour of the spec style's rulers and dimension labels.
    pub marks: &'static str,
    pub btn_text: &'static str,
    pub font: &'static str,
    pub fs: f64,
    pub rough: f64,
    pub double: bool,
    pub hachure: bool,
    pub radius: f64,
    pub grid: Option<Grid>,
    pub upper: bool,
    pub dims: bool,
    pub blocks: bool,
    pub weight: u32,
    pub dim: f64,
    /// Shades for the colour flags, in the order red, green, blue, orange, gray.
    pub colors: [&'static str; 5],
}

impl Style {
    /// Fill behind a selected (`*`) row, button or tab: the strong colour mixed 25 % toward ink, so
    /// it stands out from the surface in every style and is still made of base colours only.
    pub fn sel(&self) -> String {
        let rgb = |s: &str| -> Option<[f64; 3]> {
            if s.len() != 7 || !s.starts_with('#') {
                return None;
            }
            let p = |i: usize| u8::from_str_radix(&s[1 + i * 2..3 + i * 2], 16).ok().map(f64::from);
            Some([p(0)?, p(1)?, p(2)?])
        };
        match (rgb(self.ink), rgb(self.strong)) {
            (Some(f), Some(b)) => {
                let m = |i: usize| (f[i] * 0.25 + b[i] * 0.75).round() as u8;
                format!("#{:02x}{:02x}{:02x}", m(0), m(1), m(2))
            }
            _ => self.strong.to_string(),
        }
    }
}

/// The clean values; every other style is this plus overrides.
pub const BASE: Style = Style {
    bg: "#ffffff",
    surface: "#ffffff",
    ink: "#2b2f36",
    sw: 1.5,
    strong: "#e9ecf0",
    mute: "#a3a9b3",
    accent: "#2b2f36",
    marks: "#d6249f",
    btn_text: "#ffffff",
    font: SANS,
    fs: 1.0,
    rough: 0.0,
    double: false,
    hachure: false,
    radius: 6.0,
    grid: None,
    upper: false,
    dims: false,
    blocks: false,
    weight: 400,
    dim: 0.45,
    colors: ["#d92d20", "#15803d", "#2563eb", "#c2410c", "#6b7280"],
};

#[cfg(feature = "style-sketch")]
fn sketch() -> Style {
    Style {
        bg: "#fbf8f1",
        surface: "#fbf8f1",
        ink: "#33312e",
        sw: 1.6,
        rough: 1.6,
        double: true,
        hachure: true,
        strong: "#cfc8b8",
        mute: "#9b958a",
        accent: "#33312e",
        font: "'Patrick Hand', 'Comic Sans MS', cursive",
        fs: 1.15,
        radius: 0.0,
        colors: ["#c8321f", "#3f7d3a", "#2e5fa8", "#b8590a", "#6f6a60"],
        ..BASE
    }
}

#[cfg(feature = "style-drawn")]
fn drawn() -> Style {
    Style {
        ink: "#1e1e1e",
        sw: 1.7,
        rough: 2.1,
        double: true,
        hachure: true,
        strong: "#b8c4d6",
        mute: "#8a8f98",
        accent: "#1e1e1e",
        font: "'Indie Flower', 'Comic Sans MS', cursive",
        fs: 1.12,
        radius: 9.0,
        colors: ["#e03131", "#2f9e44", "#1971c2", "#e8590c", "#6c757d"],
        ..BASE
    }
}

#[cfg(feature = "style-blueprint")]
fn blueprint() -> Style {
    Style {
        bg: "#1d4f91",
        surface: "#1d4f91",
        ink: "#eaf2ff",
        sw: 1.2,
        strong: "#3566a8",
        mute: "#8fb3e6",
        accent: "#eaf2ff",
        btn_text: "#1d4f91",
        font: MONO,
        fs: 0.92,
        radius: 0.0,
        upper: true,
        grid: Some(Grid { dots: false, step: 20.0, color: "#2c5fa5" }),
        dim: 0.55,
        colors: ["#ff8a8a", "#7be0a0", "#a9c8ff", "#ffb870", "#c4d0e0"],
        ..BASE
    }
}

#[cfg(feature = "style-dark")]
fn dark() -> Style {
    Style {
        bg: "#15171c",
        surface: "#1b1e25",
        ink: "#d8dce4",
        strong: "#2a2f3a",
        mute: "#5d6470",
        accent: "#d8dce4",
        btn_text: "#0d1017",
        radius: 8.0,
        dim: 0.6,
        colors: ["#ff6b6b", "#5fd38d", "#7aa2ff", "#ffa94d", "#9aa3b2"],
        ..BASE
    }
}

#[cfg(feature = "style-whiteboard")]
fn whiteboard() -> Style {
    Style {
        bg: "#fdfdfd",
        surface: "#fdfdfd",
        ink: "#1e3a8a",
        sw: 3.0,
        rough: 1.3,
        strong: "#dbe4f5",
        mute: "#94a3b8",
        accent: "#1e3a8a",
        font: "'Permanent Marker', 'Comic Sans MS', cursive",
        fs: 0.95,
        radius: 0.0,
        colors: ["#d12020", "#1b7f3a", "#1d4ed8", "#c2530a", "#64748b"],
        ..BASE
    }
}

#[cfg(feature = "style-notebook")]
fn notebook() -> Style {
    Style {
        bg: "#fffef8",
        surface: "#fffef8",
        ink: "#55585e",
        sw: 1.1,
        rough: 1.1,
        double: true,
        hachure: true,
        strong: "#c4c4c4",
        mute: "#a9abb0",
        accent: "#55585e",
        font: "Kalam, 'Comic Sans MS', cursive",
        fs: 1.05,
        radius: 0.0,
        grid: Some(Grid { dots: true, step: 16.0, color: "#c9c9c9" }),
        colors: ["#c0392b", "#2f7d4f", "#2a6fdb", "#b45309", "#6b6e75"],
        ..BASE
    }
}

#[cfg(feature = "style-terminal")]
fn terminal() -> Style {
    Style {
        bg: "#0b0f0b",
        surface: "#0b0f0b",
        ink: "#39ff7a",
        sw: 1.0,
        strong: "#123a1f",
        mute: "#1f8a45",
        accent: "#39ff7a",
        btn_text: "#0b0f0b",
        font: MONO,
        fs: 0.92,
        radius: 0.0,
        dim: 0.6,
        colors: ["#ff5f5f", "#39ff7a", "#5fa8ff", "#ffa640", "#8f9a90"],
        ..BASE
    }
}

#[cfg(feature = "style-blocks")]
fn blocks() -> Style {
    Style {
        bg: "#eef0f3",
        surface: "#ffffff",
        ink: "#9aa1ac",
        sw: 0.0,
        strong: "#d3d7dd",
        mute: "#c3c8d0",
        accent: "#6b7280",
        blocks: true,
        radius: 8.0,
        colors: ["#c23b3b", "#2f8a57", "#3b6fd4", "#c2570c", "#6b7280"],
        ..BASE
    }
}

#[cfg(feature = "style-spec")]
fn spec() -> Style {
    Style {
        ink: "#4b5563",
        sw: 1.0,
        accent: "#4b5563",
        radius: 0.0,
        dims: true,
        colors: ["#d92d20", "#15803d", "#1d4ed8", "#c2410c", "#6b7280"],
        ..BASE
    }
}

#[cfg(feature = "style-bold")]
fn bold() -> Style {
    Style {
        ink: "#000000",
        sw: 3.5,
        strong: "#dddddd",
        mute: "#777777",
        accent: "#000000",
        radius: 10.0,
        fs: 1.08,
        weight: 700,
        colors: ["#d00000", "#007a33", "#0033cc", "#cc5500", "#555555"],
        ..BASE
    }
}

#[cfg(feature = "style-clean")]
fn clean() -> Style {
    BASE
}

/// Compiled styles in their documented order.
const STYLES: &[(&str, fn() -> Style)] = &[
    #[cfg(feature = "style-clean")]
    ("clean", clean),
    #[cfg(feature = "style-sketch")]
    ("sketch", sketch),
    #[cfg(feature = "style-drawn")]
    ("drawn", drawn),
    #[cfg(feature = "style-blueprint")]
    ("blueprint", blueprint),
    #[cfg(feature = "style-dark")]
    ("dark", dark),
    #[cfg(feature = "style-whiteboard")]
    ("whiteboard", whiteboard),
    #[cfg(feature = "style-notebook")]
    ("notebook", notebook),
    #[cfg(feature = "style-terminal")]
    ("terminal", terminal),
    #[cfg(feature = "style-blocks")]
    ("blocks", blocks),
    #[cfg(feature = "style-spec")]
    ("spec", spec),
    #[cfg(feature = "style-bold")]
    ("bold", bold),
];

/// Names of the compiled styles, in order.
pub fn style_names() -> Vec<&'static str> {
    STYLES.iter().map(|(n, _)| *n).collect()
}

/// The style with this exact name, if it is compiled in.
pub fn style_by_name(name: &str) -> Option<Style> {
    STYLES.iter().find(|(n, _)| *n == name).map(|(_, f)| f())
}

/// Is this the name of a compiled style?
pub fn has_style(name: &str) -> bool {
    STYLES.iter().any(|(n, _)| *n == name)
}

/// Looks a style up. Unknown (or compiled-out) names fall back to the first
/// compiled style; with no style compiled in, to the base values.
/// Returns the effective style name too.
pub fn lookup(name: &str) -> (&'static str, Style) {
    if let Some((n, f)) = STYLES.iter().find(|(n, _)| *n == name) {
        return (n, f());
    }
    match STYLES.first() {
        Some((n, f)) => (n, f()),
        None => ("clean", BASE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(hex: &str) -> f64 {
        let c = |i: usize| {
            let v = u8::from_str_radix(&hex[1 + i * 2..3 + i * 2], 16).unwrap() as f64 / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * c(0) + 0.7152 * c(1) + 0.0722 * c(2)
    }

    fn contrast(a: &str, b: &str) -> f64 {
        let (la, lb) = (lum(a), lum(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn colour_shades_have_contrast() {
        let mut bad = vec![];
        for (name, f) in STYLES {
            let st = f();
            for (i, col) in st.colors.iter().enumerate() {
                for (what, other) in [("bg", st.bg), ("surface", st.surface), ("btn_text", st.btn_text)] {
                    let c = contrast(col, other);
                    if c < 3.0 {
                        bad.push(format!("{name} colour {i} {col} vs {what} {other}: {c:.2}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
