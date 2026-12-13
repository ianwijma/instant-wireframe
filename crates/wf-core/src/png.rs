//! PNG rasteriser (feature `png`). Wraps resvg with an in-memory font database.
//! System fonts are never loaded.

use resvg::tiny_skia;
use resvg::usvg::{self, fontdb};
use std::sync::Arc;

#[cfg(feature = "font-sans")]
const LIBERATION_REGULAR: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/LiberationSans-Regular.ttf"));
#[cfg(feature = "font-sans")]
const LIBERATION_BOLD: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/LiberationSans-Bold.ttf"));
#[cfg(feature = "font-mono")]
const SHARE_TECH_MONO: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/ShareTechMono-Regular.ttf"));
#[cfg(feature = "font-patrick-hand")]
const PATRICK_HAND: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/PatrickHand-Regular.ttf"));
#[cfg(feature = "font-indie-flower")]
const INDIE_FLOWER: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/IndieFlower-Regular.ttf"));
#[cfg(feature = "font-kalam")]
const KALAM: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/Kalam-Regular.ttf"));
#[cfg(feature = "font-permanent-marker")]
const PERMANENT_MARKER: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/PermanentMarker-Regular.ttf"));

/// Names of the font groups compiled in through `font-*` features
/// (`sans`, `mono`, `patrick-hand`, `indie-flower`, `kalam`, `permanent-marker`).
pub fn embedded_fonts() -> Vec<&'static str> {
    #[allow(unused_mut)]
    let mut v: Vec<&'static str> = Vec::new();
    #[cfg(feature = "font-sans")]
    v.push("sans");
    #[cfg(feature = "font-mono")]
    v.push("mono");
    #[cfg(feature = "font-patrick-hand")]
    v.push("patrick-hand");
    #[cfg(feature = "font-indie-flower")]
    v.push("indie-flower");
    #[cfg(feature = "font-kalam")]
    v.push("kalam");
    #[cfg(feature = "font-permanent-marker")]
    v.push("permanent-marker");
    v
}

/// Characters the shaper never draws, so a missing glyph is not a problem: variation
/// selectors, zero-width and bidi format characters, invisible operators, BOM, soft hyphen.
fn never_drawn(c: char) -> bool {
    matches!(c as u32,
        0x00AD | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064 | 0xFE00..=0xFE0F | 0xFEFF | 0xE0100..=0xE01EF)
}

/// The fonts the rasteriser may use.
#[derive(Clone)]
pub struct FontSet {
    db: fontdb::Database,
    default_family: String,
}

impl Default for FontSet {
    fn default() -> Self {
        Self::new()
    }
}

impl FontSet {
    /// A set holding the fonts embedded through the `font-*` features.
    pub fn new() -> Self {
        let mut s = FontSet { db: fontdb::Database::new(), default_family: "Liberation Sans".to_string() };
        #[cfg(feature = "font-sans")]
        {
            s.db.load_font_data(LIBERATION_REGULAR.to_vec());
            s.db.load_font_data(LIBERATION_BOLD.to_vec());
        }
        #[cfg(feature = "font-mono")]
        s.db.load_font_data(SHARE_TECH_MONO.to_vec());
        #[cfg(feature = "font-patrick-hand")]
        s.db.load_font_data(PATRICK_HAND.to_vec());
        #[cfg(feature = "font-indie-flower")]
        s.db.load_font_data(INDIE_FLOWER.to_vec());
        #[cfg(feature = "font-kalam")]
        s.db.load_font_data(KALAM.to_vec());
        #[cfg(feature = "font-permanent-marker")]
        s.db.load_font_data(PERMANENT_MARKER.to_vec());
        s.refresh_generics();
        s
    }

    /// Adds a TTF/OTF font (not WOFF2).
    pub fn add_font(&mut self, bytes: &[u8]) {
        self.db.load_font_data(bytes.to_vec());
        self.refresh_generics();
    }

    pub fn len(&self) -> usize {
        self.db.len()
    }

    pub fn is_empty(&self) -> bool {
        self.db.is_empty()
    }

    fn has_family(&self, name: &str) -> bool {
        self.db.faces().any(|f| f.families.iter().any(|(n, _)| n == name))
    }

    fn first_of(&self, names: &[&str]) -> Option<String> {
        names.iter().find(|n| self.has_family(n)).map(|n| n.to_string())
    }

    /// Point serif/sans/mono/cursive at the embedded fonts that exist.
    fn refresh_generics(&mut self) {
        let any = self.db.faces().next().and_then(|f| f.families.first().map(|(n, _)| n.clone()));
        let sans = self.first_of(&["Liberation Sans"]).or(any);
        let Some(sans) = sans else { return };
        let mono = self.first_of(&["Share Tech Mono"]).unwrap_or_else(|| sans.clone());
        let cursive = self
            .first_of(&["Patrick Hand", "Indie Flower", "Kalam", "Permanent Marker"])
            .unwrap_or_else(|| sans.clone());
        self.db.set_serif_family(sans.clone());
        self.db.set_sans_serif_family(sans.clone());
        self.db.set_monospace_family(mono);
        self.db.set_cursive_family(cursive.clone());
        self.db.set_fantasy_family(cursive);
        self.default_family = sans;
    }
}

impl FontSet {
    /// The distinct characters of `text` (in order) that the rasteriser could not draw in
    /// `family` (a CSS font-family list): neither the face it picks (with the bold weight when
    /// `bold`) nor any other face in the set has a glyph. Whitespace and control characters are
    /// never reported, nor are characters the shaper never draws (variation selectors,
    /// zero-width and format characters, soft hyphen). Combining marks are checked.
    pub fn missing_glyphs(&self, text: &str, family: &str, bold: bool) -> Vec<char> {
        use skrifa::{FontRef, MetadataProvider};
        let primary = self.resolve_face(family, bold);
        let has = |id: fontdb::ID, c: char| -> bool {
            self.db
                .with_face_data(id, |data, index| FontRef::from_index(data, index).map(|f| f.charmap().map(c).is_some()).unwrap_or(false))
                .unwrap_or(false)
        };
        let mut out: Vec<char> = Vec::new();
        for c in text.chars() {
            if c.is_whitespace() || c.is_control() || never_drawn(c) || out.contains(&c) {
                continue;
            }
            if primary.map(|id| has(id, c)).unwrap_or(false) || self.db.faces().any(|f| has(f.id, c)) {
                continue;
            }
            out.push(c);
        }
        out
    }

    /// The family name of the face `family` (a CSS font-family list) resolves to, or the set's
    /// default family when none of the listed ones is loaded.
    pub fn resolved_family(&self, family: &str, bold: bool) -> String {
        self.resolve_face(family, bold)
            .and_then(|id| self.db.face(id))
            .and_then(|f| f.families.first().map(|(n, _)| n.clone()))
            .unwrap_or_else(|| self.default_family.clone())
    }

    fn resolve_face(&self, family: &str, bold: bool) -> Option<fontdb::ID> {
        let names: Vec<String> = family.split(',').map(|s| s.trim().trim_matches(|c| c == '\'' || c == '"').to_string()).filter(|s| !s.is_empty()).collect();
        let fams: Vec<fontdb::Family> = names
            .iter()
            .map(|n| match n.to_ascii_lowercase().as_str() {
                "serif" => fontdb::Family::Serif,
                "sans-serif" => fontdb::Family::SansSerif,
                "monospace" => fontdb::Family::Monospace,
                "cursive" => fontdb::Family::Cursive,
                "fantasy" => fontdb::Family::Fantasy,
                _ => fontdb::Family::Name(n),
            })
            .collect();
        let query = fontdb::Query { families: &fams, weight: fontdb::Weight(if bold { 700 } else { 400 }), ..fontdb::Query::default() };
        self.db.query(&query)
    }

    /// Width in px of `text` set in `family` (a CSS font-family list) at `size` px, as the
    /// rasteriser would lay it out (real glyph advances, fallback fonts included).
    /// Uses resvg's text layout on a one-line SVG, so no extra dependency is needed.
    /// Returns 0 when the text has no width (empty, or the layout fails).
    pub fn text_width(&self, text: &str, family: &str, size: f64, bold: bool) -> f64 {
        if text.trim().is_empty() || !size.is_finite() || size <= 0.0 {
            return 0.0;
        }
        let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><text x=\"0\" y=\"0\" font-family=\"{}\" font-size=\"{}\" font-weight=\"{}\">{}</text></svg>",
            esc(family),
            size,
            if bold { 700 } else { 400 },
            esc(text)
        );
        let db = Arc::new(self.db.clone());
        let resolver = usvg::FontdbResolver::new(move || db);
        let opt = usvg::Options { font_family: self.default_family.clone(), ..usvg::Options::default() };
        let resolvers = usvg::Resolvers { font: &resolver, ..usvg::Resolvers::default() };
        let Ok(tree) = usvg::Tree::from_str(&svg, &opt, &resolvers) else { return 0.0 };
        fn widest(g: &usvg::Group) -> f64 {
            let mut best = 0.0f64;
            for n in g.children() {
                match n {
                    usvg::Node::Text(t) => best = best.max(t.bounding_box().width() as f64),
                    usvg::Node::Group(c) => best = best.max(widest(c)),
                    _ => {}
                }
            }
            best
        }
        widest(tree.root())
    }
}

/// Rasterises an SVG string at `scale` and returns PNG bytes.
pub fn render_png(svg: &str, scale: f64, fonts: &FontSet) -> Result<Vec<u8>, String> {
    let db = Arc::new(fonts.db.clone());
    let resolver = usvg::FontdbResolver::new(move || db);
    let opt = usvg::Options { font_family: fonts.default_family.clone(), ..usvg::Options::default() };
    let resolvers = usvg::Resolvers { font: &resolver, ..usvg::Resolvers::default() };
    let tree = usvg::Tree::from_str(svg, &opt, &resolvers).map_err(|e| e.to_string())?;
    let scale = if scale.is_finite() && scale > 0.0 { scale as f32 } else { 1.0 };
    let size = tree.size().to_int_size().scale_by(scale).ok_or("invalid image size")?;
    let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height()).ok_or("could not allocate pixmap")?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap.encode_png().map_err(|e| e.to_string())
}
