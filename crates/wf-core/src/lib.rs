//! instant-wireframe core: text in, SVG (and with the `png` feature, PNG) out.

mod parser;
mod render;
mod style;

#[cfg(feature = "png")]
mod png;

pub use parser::{parse, statements, Doc, Item};
pub use render::{f1, render, render_auto, render_doc, sheet, Mulberry, Opts, Rendered, SheetOpts};
pub use style::{style_names, Style};

#[cfg(feature = "png")]
pub use png::{embedded_fonts, render_png, FontSet};
