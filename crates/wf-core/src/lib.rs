//! instant-wireframe core: text in, SVG (and with the `png` feature, PNG) out.

mod check;
pub mod diagnostic;
mod icons;
mod layout;
pub mod limits;
mod parser;
mod render;
mod style;

#[cfg(feature = "png")]
mod png;

pub use check::{check, check_with, json_str, Glyphs, Finding, Kind, Report, ReportItem, Summary, MAX_FINDINGS, MAX_PAIRS};
pub use diagnostic::{diagnostics, finding_diagnostics, format_all, Diagnostic};
pub use layout::{layout, Entry, Layout, Measure, EST_EM, EST_EM_BLOCKS};
pub use parser::{parse, parse_with, statements, Doc, Item, NoFiles, Resolve, Warning};
#[doc(hidden)]
pub use parser::{commands, flags_for, ALIAS, BOX, COLORS, CONTROL, POINT, PRESETS};
pub use render::{f1, render, render_auto, render_auto_doc, render_auto_with, render_doc, sheet,Mulberry, Opts, Rendered, SheetOpts};
pub use style::{style_by_name, style_names, Style};

#[cfg(feature = "png")]
pub use png::{embedded_fonts, render_png, FontSet};
