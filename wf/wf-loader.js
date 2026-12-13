// wf-loader.js: loads instant-wireframe in the browser.
//   SVG build loads at init(). PNG build and fonts load on the first renderPng().
//
//   import { init, renderSvg, renderPng, preload, addFont } from "./wf-loader.js";
//   await init({ base: "." });                      // folder holding pkg/ and fonts/
//   const { svg } = renderSvg("phone\nstatus", { style: "clean" });
//   const png = await renderPng("phone", { style: "sketch", scale: 2 });  // Uint8Array
//
// Options on init(): base, pkg {svg, png} (override package folders),
//   fontsBase (override font folder), pngEmbedded [names] (fonts known to be
//   compiled into the png build, never fetched).

const FILES = {
  sans: ["LiberationSans-Regular.ttf", "LiberationSans-Bold.ttf"],
  mono: ["ShareTechMono-Regular.ttf"],
  "patrick-hand": ["PatrickHand-Regular.ttf"],
};

// Three browser fonts: plain (sans), hand-drawn (patrick-hand), mono.
// drawn, notebook and whiteboard have their own CSS fonts, which the browser
// build does not ship; the PNG rasteriser falls back to the hand-drawn font.
const STYLE_FONTS = {
  clean: ["sans"], dark: ["sans"], blocks: ["sans"], bold: ["sans"],
  spec: ["sans", "mono"], blueprint: ["mono"], terminal: ["mono"],
  sketch: ["patrick-hand"], drawn: ["patrick-hand"],
  whiteboard: ["patrick-hand"], notebook: ["patrick-hand"],
};

/** Font names a style needs. `all` or `a,b` = union plus sans (captions). */
export function fontsFor(style) {
  const s = (style == null || style === "" ? "clean" : String(style)).trim();
  const names = s === "all" ? Object.keys(STYLE_FONTS) : s.split(",").map((x) => x.trim());
  const multi = s === "all" || names.length > 1;
  const out = new Set(multi ? ["sans"] : []);
  for (const n of names) for (const f of STYLE_FONTS[n] || ["sans"]) out.add(f);
  return [...out];
}

let base = ".";
let pkgDir = { svg: "./pkg/svg", png: "./pkg/png" };
let fontsBase = "./fonts";
let pngEmbedded = [];
let svgMod = null;
let svgReady = null;
let pngMod = null;
let pngReady = null;
let embedded = new Set();
const fontFetch = new Map(); // name -> Promise<Uint8Array[]>
const provided = new Map(); // name -> Uint8Array[] (addFont)
const registered = new Map(); // name -> Promise (registration done)
const registeredBytes = new Set(); // provided arrays already registered

const join = (a, b) => a.replace(/\/+$/, "") + "/" + b.replace(/^\.?\/+/, "");

async function loadBuild(dir) {
  const js = new URL(join(dir, "wf_wasm.js"), import.meta.url);
  const wasm = new URL(join(dir, "wf_wasm_bg.wasm"), import.meta.url);
  const mod = await import(js.href);
  await mod.default({ module_or_path: fetch(wasm) });
  return mod;
}

function resolveBase(b) {
  // Relative bases are resolved against this module so the page URL never matters.
  return new URL(b, import.meta.url).href.replace(/\/+$/, "");
}

let configured = false;
function configure(opts) {
  if (configured) return;
  configured = true;
  base = resolveBase(opts.base ?? ".");
  pkgDir = { svg: opts.pkg?.svg ?? `${base}/pkg/svg`, png: opts.pkg?.png ?? `${base}/pkg/png` };
  fontsBase = opts.fontsBase ?? `${base}/fonts`;
  pngEmbedded = opts.pngEmbedded ?? [];
}

/** Loads the SVG build. Safe to call more than once. */
export function init(opts = {}) {
  configure(opts);
  if (!svgReady) svgReady = loadBuild(pkgDir.svg).then((m) => (svgMod = m));
  return svgReady;
}

/** Synchronous after init() resolved. Returns {svg, width, height, warnings}. */
export function renderSvg(src, { style, seed } = {}) {
  if (!svgMod) throw new Error("wf-loader: await init() first");
  return svgMod.render_svg(src, style, seed);
}

function loadPng() {
  if (!pngReady) {
    pngReady = loadBuild(pkgDir.png).then((m) => {
      pngMod = m;
      embedded = new Set([...m.embedded_fonts(), ...pngEmbedded]);
      return m;
    });
  }
  return pngReady;
}

function fetchFont(name) {
  if (!fontFetch.has(name)) {
    const files = FILES[name];
    if (!files) throw new Error(`wf-loader: unknown font "${name}"`);
    fontFetch.set(
      name,
      Promise.all(
        files.map(async (f) => {
          const r = await fetch(join(fontsBase, f));
          if (!r.ok) throw new Error(`wf-loader: font ${f}: HTTP ${r.status}`);
          return new Uint8Array(await r.arrayBuffer());
        }),
      ),
    );
  }
  return fontFetch.get(name);
}

// Fonts the page did not provide and the png build does not embed.
// Before the png build is up, `embedded` is only the init() hint.
function toFetch(names) {
  return names.filter((n) => !provided.has(n) && !embedded.has(n) && !pngEmbedded.includes(n));
}

function registerNow(bytesList) {
  for (const b of bytesList) pngMod.register_font(b);
}

// Registers every font in `names` (once). Needs the png build to be up.
function registerFonts(names) {
  const jobs = [];
  for (const n of names) {
    if (embedded.has(n) || registered.has(n)) {
      if (registered.has(n)) jobs.push(registered.get(n));
      continue;
    }
    if (provided.has(n)) continue; // registered by addFont
    const p = fetchFont(n).then(registerNow);
    registered.set(n, p);
    jobs.push(p);
  }
  return Promise.all(jobs);
}

/** Starts downloads now. preload({png: true, fonts: ["sans"]}). */
export function preload({ png = false, fonts = [], ...opts } = {}) {
  configure(opts); // same options as init(); lets preload run before init()
  const jobs = [];
  if (png) jobs.push(loadPng());
  for (const n of fonts) if (!provided.has(n) && !pngEmbedded.includes(n)) jobs.push(fetchFont(n));
  return Promise.all(jobs);
}

/** Page-provided font bytes (TTF/OTF). Registered once the png build is up. */
export function addFont(name, bytes) {
  const u8 = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  if (!provided.has(name)) provided.set(name, []);
  provided.get(name).push(u8);
  if (pngMod) registerNow([u8]);
  else registeredBytes.add(u8);
}

/** Renders a PNG. Loads the png build and the needed fonts on first use. */
export async function renderPng(src, { style, scale, seed } = {}) {
  configure({});
  const need = fontsFor(style);
  // Start the png wasm and the missing fonts together.
  const pngP = loadPng();
  for (const n of toFetch(need)) fetchFont(n);
  await pngP;
  // Page-provided fonts queued before the png build was up.
  if (registeredBytes.size) {
    const q = [...registeredBytes];
    registeredBytes.clear();
    registerNow(q);
  }
  await registerFonts(need);
  return pngMod.render_png(src, style, scale, seed);
}
