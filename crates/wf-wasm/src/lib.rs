use js_sys::{Array, Object, Reflect};
use wasm_bindgen::prelude::*;

fn opts(style: Option<String>, seed: Option<f64>, scale: Option<f64>) -> wf_core::Opts {
    wf_core::Opts { style, seed, scale, ..wf_core::Opts::default() }
}

/// Renders SVG. Returns `{svg, width, height, warnings}`.
#[wasm_bindgen]
pub fn render_svg(src: &str, style: Option<String>, seed: Option<f64>) -> Object {
    let r = wf_core::render(src, &opts(style, seed, None));
    let o = Object::new();
    let warnings = Array::new();
    for w in &r.warnings {
        warnings.push(&JsValue::from_str(&w.to_string()));
    }
    let _ = Reflect::set(&o, &"svg".into(), &JsValue::from_str(&r.svg));
    let _ = Reflect::set(&o, &"width".into(), &JsValue::from_f64(r.width));
    let _ = Reflect::set(&o, &"height".into(), &JsValue::from_f64(r.height));
    let _ = Reflect::set(&o, &"warnings".into(), &warnings);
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
    let r = wf_core::render(src, &opts(style, seed, None));
    FONTS.with(|f| wf_core::render_png(&r.svg, scale.unwrap_or(1.0), &f.borrow())).map_err(|e| JsValue::from_str(&e))
}
