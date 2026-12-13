// Playground: wires the editor, the real WASM renderer and the page together.
// The renderer is web/wf-loader.js plus the WASM builds (see scripts/build-playground.sh).

import { createEditor } from "./editor.js";
import { EXAMPLES } from "./examples.js";
import { COMMANDS, FLAGS, COLOURS, AMOUNTS, RULES } from "./reference.js";
import { encodeShare, decodeShare } from "./share.js";

const STYLES = ["clean", "sketch", "drawn", "blueprint", "dark", "whiteboard", "notebook", "terminal", "blocks", "spec", "bold"];
const ALL = "all";
const THUMB_SRC = "s 150 100\nt 12 10 Title .b\np 12 34 138 52\nbtn 12 62 70 88 Go\nchip 80 66 138 88 Tag .f\n";
const $ = (id) => document.getElementById(id);

// localStorage can throw (private mode, blocked): every access goes through these.
const store = {
  get(k) { try { return localStorage.getItem(k); } catch { return null; } },
  set(k, v) { try { localStorage.setItem(k, v); } catch { /* ignore */ } },
};

const state = { style: "clean", fit: true, zoom: 1, last: null, ready: false, wf: null };

// ---------- small helpers ----------
let toastTimer = 0;
function toast(msg, bad = false) {
  const t = $("toast");
  t.textContent = msg;
  t.classList.toggle("bad", bad);
  t.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => t.classList.remove("show"), 2200);
}

async function copyText(text) {
  try {
    // A sandboxed frame (opaque origin, no clipboard permission) logs a policy error on every call: skip the API there.
    // (location.origin is the URL's origin; window.origin is "null" for an opaque origin)
    if (window.origin === "null" || !navigator.clipboard) throw new Error("no clipboard api");
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.cssText = "position:fixed;opacity:0;top:0;left:0";
    document.body.append(ta);
    ta.select();
    let ok = false;
    try { ok = document.execCommand("copy"); } catch { /* ignore */ }
    ta.remove();
    return ok;
  }
}

function download(blob, name) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 4000);
}

const svgUrl = (svg) => URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));

// ---------- editor ----------
const editor = createEditor({
  textarea: $("src"),
  layer: $("layer"),
  pre: $("hl"),
  band: $("band"),
  marks: $("marks"),
  gutter: $("gutter"),
  onChange: () => { scheduleRender(); scheduleSave(); markExample(); },
  onCaret: (ln, col) => { $("pos").textContent = `Ln ${ln}, Col ${col}`; },
});

let saveTimer = 0;
function scheduleSave() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    store.set("wf-pg-src", editor.value);
    store.set("wf-pg-style", state.style);
  }, 300);
}

// ---------- render ----------
let renderTimer = 0;
function scheduleRender() {
  clearTimeout(renderTimer);
  renderTimer = setTimeout(doRender, 90);
}

function parseWarning(w) {
  const m = /^line (\d+): "([\s\S]*?)": ([\s\S]*)$/.exec(w);
  return m ? { line: +m[1], stmt: m[2], msg: m[3] } : { line: 0, stmt: "", msg: w };
}

function showWarnings(list) {
  const ul = $("warnList");
  ul.replaceChildren();
  for (const w of list) {
    const li = document.createElement("li");
    const b = document.createElement("button");
    b.type = "button";
    if (w.line) {
      const ln = document.createElement("span");
      ln.className = "ln";
      ln.textContent = `L${w.line}`;
      b.append(ln);
      b.addEventListener("click", () => editor.goToLine(w.line));
    } else b.disabled = true;
    const msg = document.createElement("span");
    msg.className = "msg";
    msg.textContent = w.msg;
    b.append(msg);
    if (w.stmt) {
      const st = document.createElement("code");
      st.textContent = w.stmt;
      b.append(st);
    }
    li.append(b);
    ul.append(li);
  }
  $("warns").classList.toggle("has", list.length > 0);
  $("warnsText").textContent = list.length === 0 ? "No warnings" : list.length === 1 ? "1 warning" : `${list.length} warnings`;
  editor.setMarks(list.filter((w) => w.line).map((w) => w.line));
}

let imgSeq = 0;
async function doRender() {
  if (!state.ready) return;
  const src = editor.value;
  const t0 = performance.now();
  let res;
  try {
    res = state.wf.renderSvg(src, { style: state.style });
  } catch (e) {
    $("stageMsg").textContent = `Render failed: ${e}`;
    $("stageMsg").hidden = false;
    return;
  }
  const dt = performance.now() - t0;
  $("ms").textContent = dt < 0.1 ? "<0.1 ms" : `${dt < 10 ? dt.toFixed(1) : Math.round(dt)} ms`;
  showWarnings(res.warnings.map(parseWarning));
  state.last = { svg: res.svg, w: res.width, h: res.height, style: state.style };
  $("dims").textContent = `${Math.round(res.width)} × ${Math.round(res.height)}`;

  // Swap the picture only when the new one is decoded: no blank frame, no jump.
  const seq = ++imgSeq;
  const url = svgUrl(res.svg);
  const probe = new Image();
  probe.src = url;
  try { await probe.decode(); } catch { /* an SVG that fails to decode shows nothing new */ }
  if (seq !== imgSeq) { URL.revokeObjectURL(url); return; }
  const out = $("out");
  const old = out.src;
  out.src = url;
  if (old.startsWith("blob:")) URL.revokeObjectURL(old);
  $("stageMsg").hidden = true;
  applyZoom();
}

// ---------- zoom ----------
function applyZoom() {
  const l = state.last;
  if (!l) return;
  const stage = $("stage");
  if (state.fit) {
    const pad = 40;
    const aw = Math.max(stage.clientWidth - pad, 60);
    const ah = Math.max(stage.clientHeight - pad, 60);
    state.zoom = Math.min(1, aw / l.w, ah / l.h);
  }
  const out = $("out");
  out.style.width = `${l.w * state.zoom}px`;
  out.style.height = `${l.h * state.zoom}px`;
  $("zVal").textContent = `${Math.round(state.zoom * 100)}%`;
  $("zFit").setAttribute("aria-pressed", String(state.fit));
}
function setZoom(z) {
  state.fit = false;
  state.zoom = Math.min(4, Math.max(0.1, z));
  applyZoom();
}
$("zIn").addEventListener("click", () => setZoom(state.zoom * 1.25));
$("zOut").addEventListener("click", () => setZoom(state.zoom / 1.25));
$("zVal").addEventListener("click", () => setZoom(1));
$("zFit").addEventListener("click", () => { state.fit = true; applyZoom(); });
$("stage").addEventListener("wheel", (e) => {
  if (!e.ctrlKey && !e.metaKey) return;
  e.preventDefault();
  setZoom(state.zoom * (e.deltaY < 0 ? 1.1 : 1 / 1.1));
}, { passive: false });
new ResizeObserver(() => { if (state.fit) applyZoom(); }).observe($("stage"));

// ---------- styles ----------
function buildChips() {
  const box = $("styles");
  const mk = (name, inner) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "chip";
    b.dataset.style = name;
    b.setAttribute("role", "radio");
    b.innerHTML = `<span class="thumb">${inner}</span><span class="nm">${name === ALL ? "all styles" : name}</span>`;
    b.addEventListener("click", () => setStyle(name));
    box.append(b);
    return b;
  };
  for (const s of STYLES) {
    let inner = "";
    try {
      inner = `<img alt="" src="${svgUrl(state.wf.renderSvg(THUMB_SRC, { style: s }).svg)}">`;
    } catch { /* thumbnail is decoration only */ }
    mk(s, inner);
  }
  mk(ALL, '<svg class="ic"><use href="#i-all"/></svg>');
  box.addEventListener("keydown", (e) => {
    const keys = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };
    if (!(e.key in keys)) return;
    e.preventDefault();
    const names = [...STYLES, ALL];
    setStyle(names[(names.indexOf(state.style) + keys[e.key] + names.length) % names.length], true);
  });
  markChips();
}

function markChips() {
  for (const c of $("styles").children) {
    const on = c.dataset.style === state.style;
    c.setAttribute("aria-checked", String(on));
    c.tabIndex = on ? 0 : -1;
    if (on && c.scrollIntoView && state.ready) c.scrollIntoView({ block: "nearest", inline: "nearest" });
  }
}

function setStyle(name, focus = false) {
  state.style = name;
  markChips();
  if (focus) $("styles").querySelector(`[data-style="${name}"]`)?.focus();
  doRender();
  scheduleSave();
}

// ---------- examples ----------
// Two views of the same list: an always-visible strip and a gallery. Plain elements only:
// no popover API, no storage, nothing that a locked sandboxed frame or an older browser can refuse.
function buildExamples() {
  $("exCount").textContent = `(${EXAMPLES.length})`;
  for (const ul of [$("exampleStrip"), $("exampleList")]) {
    for (const ex of EXAMPLES) {
      const li = document.createElement("li");
      const b = document.createElement("button");
      b.type = "button";
      b.className = "ex-item";
      b.dataset.id = ex.id;
      b.title = ex.name;
      b.innerHTML = `<span class="thumb"></span><span class="nm"></span>`;
      b.lastChild.textContent = ex.name;
      b.addEventListener("click", () => {
        setGallery(false);
        editor.value = ex.src;
        markExample();
        doRender();
        scheduleSave();
        editor.focus();
      });
      li.append(b);
      ul.append(li);
    }
  }
  $("examplesBtn").addEventListener("click", () => setGallery($("gallery").hidden));
  $("galleryClose").addEventListener("click", () => setGallery(false));
  $("gallery").addEventListener("keydown", (e) => { if (e.key === "Escape") setGallery(false); });
}

function setGallery(open) {
  const g = $("gallery");
  g.hidden = !open;
  $("examplesBtn").setAttribute("aria-expanded", String(open));
  if (open) {
    setRef(false);
    g.querySelector(".ex-item[aria-current='true'], .ex-item")?.focus({ preventScroll: true });
  } else if (g.contains(document.activeElement)) $("examplesBtn").focus();
}

// Highlight the example whose source is in the editor (none once it is edited).
function markExample() {
  const cur = EXAMPLES.find((x) => x.src === editor.value)?.id;
  for (const b of document.querySelectorAll(".ex-item")) b.setAttribute("aria-current", String(b.dataset.id === cur));
}

// Thumbnails are drawn by the renderer itself, in the clean style, once it is ready.
function drawExampleThumbs() {
  for (const ex of EXAMPLES) {
    let url = "";
    try { url = svgUrl(state.wf.renderSvg(ex.src, { style: "clean" }).svg); } catch { continue; }
    for (const t of document.querySelectorAll(`.ex-item[data-id="${ex.id}"] .thumb`)) {
      const img = document.createElement("img");
      img.alt = "";
      img.src = url;
      t.replaceChildren(img);
    }
  }
}

// ---------- actions ----------
$("copySrc").addEventListener("click", async () => toast((await copyText(editor.value)) ? "Source copied" : "Copy failed", false));

$("shareBtn").addEventListener("click", async () => {
  const hash = await encodeShare(editor.value, state.style);
  // In a sandboxed frame (opaque origin) location.origin is "null" but location.href is still the real address.
  const url = `${location.href.split("#")[0]}${hash}`;
  if (await copyText(url)) toast("Link copied");
  else {
    history.replaceState(null, "", hash);
    toast("Copy failed. The link is in the address bar.", true);
  }
});

$("dlSvg").addEventListener("click", () => {
  const l = state.last;
  if (!l) return;
  download(new Blob([l.svg], { type: "image/svg+xml" }), `wireframe-${l.style}.svg`);
});

const pngBtn = $("dlPng");
function warmPng() {
  if (!state.ready || state.pngWarm === state.style) return;
  state.pngWarm = state.style;
  state.wf.preload({ png: true, fonts: state.wf.fontsFor(state.style) }).catch(() => { state.pngWarm = null; });
}
pngBtn.addEventListener("pointerenter", warmPng);
pngBtn.addEventListener("focus", warmPng);
pngBtn.addEventListener("click", async () => {
  if (!state.ready || pngBtn.classList.contains("busy")) return;
  pngBtn.classList.add("busy");
  pngBtn.setAttribute("aria-busy", "true");
  const style = state.style;
  try {
    const bytes = await state.wf.renderPng(editor.value, { style, scale: 2 });
    download(new Blob([bytes], { type: "image/png" }), `wireframe-${style}.png`);
  } catch (e) {
    toast(`PNG failed: ${e?.message || e}`, true);
  } finally {
    pngBtn.classList.remove("busy");
    pngBtn.removeAttribute("aria-busy");
  }
});

// ---------- theme ----------
const dark = matchMedia("(prefers-color-scheme: dark)");
const effective = () => document.documentElement.dataset.theme || (dark.matches ? "dark" : "light");
function syncThemeBtn() {
  const e = effective();
  $("themeBtn").dataset.eff = e;
  $("themeBtn").title = $("themeBtn").ariaLabel = e === "dark" ? "Switch to light theme" : "Switch to dark theme";
}
$("themeBtn").addEventListener("click", () => {
  const next = effective() === "dark" ? "light" : "dark";
  document.documentElement.dataset.theme = next;
  store.set("wf-pg-theme", next);
  syncThemeBtn();
});
dark.addEventListener("change", syncThemeBtn);
syncThemeBtn();

// ---------- split ----------
const split = $("split");
const divider = $("divider");
const narrow = matchMedia("(max-width: 760px)");
const defaultSplit = () => (narrow.matches ? 36 : 45);
let pct = Math.min(80, Math.max(20, Number(store.get("wf-pg-split")) || defaultSplit()));
function setSplit(p, save = true) {
  pct = Math.min(80, Math.max(20, p));
  split.style.setProperty("--split", `${pct}%`);
  divider.setAttribute("aria-valuenow", String(Math.round(pct)));
  if (save) store.set("wf-pg-split", String(Math.round(pct)));
}
function syncOrientation() { divider.setAttribute("aria-orientation", narrow.matches ? "horizontal" : "vertical"); }
narrow.addEventListener("change", syncOrientation);
syncOrientation();
setSplit(pct, false);
divider.addEventListener("pointerdown", (e) => {
  divider.setPointerCapture(e.pointerId);
  split.classList.add("dragging");
  const move = (ev) => {
    const r = split.getBoundingClientRect();
    setSplit(narrow.matches ? ((ev.clientY - r.top) / r.height) * 100 : ((ev.clientX - r.left) / r.width) * 100);
  };
  const up = () => {
    split.classList.remove("dragging");
    divider.removeEventListener("pointermove", move);
    divider.removeEventListener("pointerup", up);
    divider.removeEventListener("pointercancel", up);
  };
  divider.addEventListener("pointermove", move);
  divider.addEventListener("pointerup", up);
  divider.addEventListener("pointercancel", up);
});
divider.addEventListener("keydown", (e) => {
  const d = { ArrowLeft: -3, ArrowUp: -3, ArrowRight: 3, ArrowDown: 3 }[e.key];
  if (d) { e.preventDefault(); setSplit(pct + d); }
  else if (e.key === "Home") { e.preventDefault(); setSplit(20); }
  else if (e.key === "End") { e.preventDefault(); setSplit(80); }
});
divider.addEventListener("dblclick", () => setSplit(defaultSplit()));

// ---------- reference ----------
function el(tag, cls, text) {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (text != null) n.textContent = text;
  return n;
}

function buildReference() {
  const body = $("refBody");
  const section = (title, hint) => {
    const s = el("section", "ref-sec");
    const h = el("h3", null, title);
    if (hint) h.append(el("span", null, hint));
    s.append(h);
    body.append(s);
    return s;
  };
  const codeBtn = (text) => {
    const b = el("button", "ex", text);
    b.type = "button";
    b.title = "Add this line to the editor";
    b.addEventListener("click", () => { editor.insertLine(text); toast("Line added"); });
    return b;
  };

  const sec1 = section("Commands", "click an example to add it");
  for (const [name, what, args, flags, docks, parts, ex] of COMMANDS) {
    const row = el("div", "row");
    row.dataset.q = [name, what, args, flags, docks, ex].join(" ").toLowerCase();
    const head = el("div", "row-h");
    head.append(el("code", "cmd", name), el("span", "what", what));
    row.append(head);
    const meta = el("div", "meta");
    if (args) meta.append(el("code", "args", args));
    if (parts) meta.append(el("span", "tag", "a | b"));
    if (docks) meta.append(el("span", "tag dock", `docks: ${docks}`));
    for (const f of flags.split(" ").filter(Boolean)) meta.append(el("code", "flag", f));
    row.append(meta, codeBtn(ex));
    sec1.append(row);
  }

  const sec2 = section("Flags", "at the end of a line");
  const grid2 = el("div", "chips");
  for (const [f, d] of FLAGS) {
    const c = el("span", "kv");
    c.dataset.q = `${f} ${d}`.toLowerCase();
    c.append(el("code", "flag", f), el("span", null, d));
    grid2.append(c);
  }
  sec2.append(grid2);

  const sec3 = section("Colours", "any item");
  const grid3 = el("div", "chips");
  for (const [f, hex] of COLOURS) {
    const c = el("span", "kv");
    c.dataset.q = `${f} colour color`;
    const sw = el("i", "sw");
    sw.style.background = hex;
    c.append(sw, el("code", "flag", f));
    grid3.append(c);
  }
  sec3.append(grid3);

  const sec4 = section("Amounts", "typed");
  for (const [f, d, ex] of AMOUNTS) {
    const row = el("div", "row slim");
    row.dataset.q = `${f} ${d} ${ex}`.toLowerCase();
    const head = el("div", "row-h");
    head.append(el("code", "flag", f), el("span", "what", d));
    row.append(head, codeBtn(ex));
    sec4.append(row);
  }

  const sec5 = section("Rules that bite");
  for (const [a, b] of RULES) {
    const row = el("div", "rule");
    row.dataset.q = `${a} ${b}`.toLowerCase();
    row.append(el("b", null, a), el("span", null, b));
    sec5.append(row);
  }
  body.append(el("p", "empty", "Nothing found."));
  body.lastChild.hidden = true;
}

function filterReference(q) {
  q = q.trim().toLowerCase();
  const body = $("refBody");
  let any = false;
  for (const sec of body.querySelectorAll(".ref-sec")) {
    let shown = 0;
    for (const n of sec.querySelectorAll("[data-q]")) {
      const hit = !q || n.dataset.q.includes(q);
      n.hidden = !hit;
      if (hit) shown++;
    }
    sec.hidden = shown === 0;
    if (shown) any = true;
  }
  body.querySelector(".empty").hidden = any;
}

function setRef(open) {
  const ref = $("ref");
  ref.classList.toggle("open", open);
  ref.inert = !open;
  $("refBtn").setAttribute("aria-expanded", String(open));
  $("app").classList.toggle("ref-open", open);
  if (open) { $("gallery").hidden = true; $("examplesBtn").setAttribute("aria-expanded", "false"); }
  if (open) $("refSearch").focus({ preventScroll: true });
  else if (ref.contains(document.activeElement)) $("refBtn").focus();
}
$("refBtn").addEventListener("click", () => setRef(!$("ref").classList.contains("open")));
$("refClose").addEventListener("click", () => setRef(false));
$("ref").addEventListener("keydown", (e) => { if (e.key === "Escape") setRef(false); });
$("refSearch").addEventListener("input", (e) => filterReference(e.target.value));

// ---------- start ----------
async function loadFromHash() {
  if (!location.hash || location.hash.length < 3) return false;
  const s = await decodeShare(location.hash);
  history.replaceState(null, "", location.pathname + location.search);
  if (!s) { toast("That link could not be read", true); return false; }
  editor.value = s.src;
  if (s.style && (STYLES.includes(s.style) || s.style === ALL)) state.style = s.style;
  return true;
}

async function start() {
  buildExamples();
  buildReference();
  const savedStyle = store.get("wf-pg-style");
  if (savedStyle && (STYLES.includes(savedStyle) || savedStyle === ALL)) state.style = savedStyle;
  const savedSrc = store.get("wf-pg-src");
  editor.value = savedSrc != null ? savedSrc : EXAMPLES[0].src;
  const fromLink = await loadFromHash();

  const slow = setTimeout(() => {
    if (!state.ready) $("stageMsg").textContent = "Still loading the renderer (WebAssembly). Slow connection?";
  }, 6000);
  try {
    state.wf = await import("./wf/wf-loader.js");
    await state.wf.init({});
  } catch (e) {
    clearTimeout(slow);
    const m = $("stageMsg");
    m.hidden = false;
    m.textContent = `The renderer did not load: ${e && e.message ? e.message : e}. Serve this folder over http(s); file:// cannot load WebAssembly.`;
    m.classList.add("error");
    console.error(e);
    return;
  }
  clearTimeout(slow);
  state.ready = true;
  markExample();
  drawExampleThumbs();
  buildChips();
  await doRender();
  document.documentElement.classList.add("ready");
  if (fromLink) scheduleSave();
  window.addEventListener("hashchange", async () => { if (await loadFromHash()) { markChips(); doRender(); } });
}
start().catch((e) => {
  console.error(e);
  const msg = `Playground failed to start: ${e && e.message ? e.message : e}`;
  if (window.__wfFatal) window.__wfFatal(msg);
  else document.body.append(msg);
});
