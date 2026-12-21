use js_sys::{Array, Object, Reflect};
use wasm_bindgen::prelude::*;

fn set(o: &Object, key: &str, v: &JsValue) {
    let _ = Reflect::set(o, &key.into(), v);
}

fn opt_str(v: &Option<String>) -> JsValue {
    v.as_deref().map(JsValue::from_str).unwrap_or(JsValue::NULL)
}

/// A diagnostic as a JS object; the keys are the Rust field names (as in `wf validate --json`).
fn diagnostic_object(d: &wf_core::Diagnostic) -> Object {
    let o = Object::new();
    set(&o, "severity", &JsValue::from_str(d.severity));
    set(&o, "kind", &JsValue::from_str(d.kind));
    set(&o, "message", &JsValue::from_str(&d.message));
    set(&o, "file", &opt_str(&d.file));
    set(&o, "line", &JsValue::from_f64(d.line as f64));
    set(&o, "column", &JsValue::from_f64(d.column as f64));
    set(&o, "end_column", &JsValue::from_f64(d.end_column as f64));
    set(&o, "source_line", &JsValue::from_str(&d.source_line));
    set(&o, "label", &JsValue::from_str(&d.label));
    set(&o, "help", &opt_str(&d.help));
    o
}

fn diagnostic_array(ds: &[wf_core::Diagnostic]) -> Array {
    let a = Array::new();
    for d in ds {
        a.push(&diagnostic_object(d));
    }
    a
}

/// Renders SVG. Returns `{svg, width, height, warnings, diagnostics}`.
/// `style` is one style name, `a,b` for a sheet of several, or `all` (same as the CLI's `-s`).
#[wasm_bindgen]
pub fn render_svg(src: &str, style: Option<String>, seed: Option<f64>) -> Object {
    let doc = wf_core::parse(src);
    let r = wf_core::render_auto_doc(&doc, style.as_deref(), seed, None);
    let o = Object::new();
    let warnings = Array::new();
    for w in &r.warnings {
        warnings.push(&JsValue::from_str(&w.to_string()));
    }
    // the render's warnings, then the layout findings of the first style ("" = the document's own)
    let names = wf_core::style_names();
    let first = style.as_deref().and_then(|s| s.split(',').map(str::trim).find(|n| names.contains(n))).unwrap_or("");
    let report = wf_core::check(&doc, first, None);
    let mut diagnostics = wf_core::diagnostics(&r.warnings, &doc.sources, &doc.order);
    diagnostics.extend(wf_core::finding_diagnostics(&report.findings, &doc.sources, &doc.order, (report.w, report.h)));
    set(&o, "svg", &JsValue::from_str(&r.svg));
    set(&o, "width", &JsValue::from_f64(r.width));
    set(&o, "height", &JsValue::from_f64(r.height));
    set(&o, "warnings", &warnings);
    set(&o, "diagnostics", &diagnostic_array(&diagnostics));
    o
}

/// Checks a source (warnings and layout findings, text widths estimated). Returns
/// `{diagnostics, formatted}`: the problems as objects
/// (`severity kind message file line column end_column source_line label help`) and as
/// rustc-style text without colour.
#[wasm_bindgen]
pub fn check(src: &str) -> Object {
    let diagnostics = wf_core::check(&wf_core::parse(src), "", None).diagnostics();
    let o = Object::new();
    set(&o, "diagnostics", &diagnostic_array(&diagnostics));
    set(&o, "formatted", &JsValue::from_str(&wf_core::format_all(&diagnostics, false)));
    o
}

#[cfg(feature = "png")]
thread_local! {
    static FONTS: std::cell::RefCell<wf_core::FontSet> = std::cell::RefCell::new(wf_core::FontSet::new());
}

/// Adds a TTF/OTF font for PNG output.
#[cfg(feature = "png")]
#[wasm_bindgen]
pub fn register_font(bytes: &[u8]) {
    FONTS.with(|f| f.borrow_mut().add_font(bytes));
}

/// Names of the fonts embedded in this build (empty without `png`).
#[wasm_bindgen]
pub fn embedded_fonts() -> Array {
    let a = Array::new();
    #[cfg(feature = "png")]
    for n in wf_core::embedded_fonts() {
        a.push(&JsValue::from_str(n));
    }
    a
}

/// No-op without the `png` feature, so callers need not branch.
#[cfg(not(feature = "png"))]
#[wasm_bindgen]
pub fn register_font(_bytes: &[u8]) {}

/// Renders a PNG.
#[cfg(feature = "png")]
#[wasm_bindgen]
pub fn render_png(src: &str, style: Option<String>, scale: Option<f64>, seed: Option<f64>) -> Result<Vec<u8>, JsValue> {
    let r = wf_core::render_auto(src, style.as_deref(), seed, None);
    FONTS.with(|f| wf_core::render_png(&r.svg, scale.unwrap_or(1.0), &f.borrow())).map_err(|e| JsValue::from_str(&e))
}
