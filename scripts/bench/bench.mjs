// Speed benchmark driver. Run through scripts/bench-speed.sh (it builds first).
// Writes docs/speed.json and docs/speed-env.json. Starts one static server and
// one headless Chromium, closes both at the end (also on error).
import { createRequire } from "node:module";
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import os from "node:os";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
// Local tool paths come from the environment:
//   PLAYWRIGHT_MODULE  path to an installed playwright package (default: "playwright")
//   CHROME_PATH        path to a headless chromium / chrome-headless-shell binary
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || "playwright");
const CHROME = process.env.CHROME_PATH;
if (!CHROME) throw new Error("Set CHROME_PATH to a headless chromium binary");

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB = path.join(ROOT, "web");
const EXTRA = path.join(ROOT, "target/bench-builds");
const RUNS = Number(process.env.REPEATS || 9);
const NATIVE_RUNS = Math.max(RUNS, 15);
const RTT = 50; // ms per request (modelled)
const LINKS = [10, 50]; // Mbit/s (modelled)

const med = (a) => { const s = [...a].sort((x, y) => x - y); const n = s.length; return n % 2 ? s[(n - 1) / 2] : (s[n / 2 - 1] + s[n / 2]) / 2; };
const r2 = (v) => Math.round(v * 100) / 100;
const records = [];
const add = (group, name, value, kind, extra = {}) => records.push({ group, name, value: r2(value), unit: "ms", kind, ...extra });

// ---- native ---------------------------------------------------------------
function native() {
  const wf = path.join(ROOT, "target/release/wf");
  if (!fs.existsSync(wf)) throw new Error("build target/release/wf first (cargo build --release -p wf-cli)");
  const out = path.join(ROOT, "target/bench-out");
  fs.mkdirSync(out, { recursive: true });
  const ex = (n) => path.join(ROOT, "explore/examples", n);
  const cases = [
    ["inbox.wf -> png (clean)", ["-f", ex("inbox.wf"), "-s", "clean", "-o", path.join(out, "a.png")]],
    ["inbox.wf -> svg (clean)", ["-f", ex("inbox.wf"), "-s", "clean", "-o", path.join(out, "a.svg")]],
    ["inbox.wf -> png (sketch)", ["-f", ex("inbox.wf"), "-s", "sketch", "-o", path.join(out, "b.png")]],
    ["inbox.wf -> svg (sketch)", ["-f", ex("inbox.wf"), "-s", "sketch", "-o", path.join(out, "b.svg")]],
    ["modal.wf -> png (clean, blur)", ["-f", ex("modal.wf"), "-s", "clean", "-o", path.join(out, "c.png")]],
    ["inbox.wf -> png (clean, -x 0.5)", ["-f", ex("inbox.wf"), "-s", "clean", "-x", "0.5", "-o", path.join(out, "d.png")]],
  ];
  for (const [name, caseArgs] of cases) {
    const args = [...caseArgs, "--no-config"]; // a user config must not change the timings
    for (let i = 0; i < 3; i++) spawnSync(wf, args, { stdio: "ignore" });
    const t = [];
    for (let i = 0; i < NATIVE_RUNS; i++) {
      const s = performance.now();
      const r = spawnSync(wf, args, { stdio: "ignore" });
      t.push(performance.now() - s);
      if (r.status !== 0) throw new Error("wf failed: " + name);
    }
    add("native", name, med(t), "measured", { runs: t.length, notes: `whole process wall time, spawn included; min ${r2(Math.min(...t))}, max ${r2(Math.max(...t))}` });
  }
}

// ---- static server --------------------------------------------------------
const TYPES = { ".js": "text/javascript", ".wasm": "application/wasm", ".ttf": "font/ttf", ".html": "text/html", ".wf": "text/plain" };
const brCache = new Map();
function brotli(file, buf) {
  if (!brCache.has(file)) {
    brCache.set(file, zlib.brotliCompressSync(buf, { params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 11, [zlib.constants.BROTLI_PARAM_SIZE_HINT]: buf.length } }));
  }
  return brCache.get(file);
}
function resolveFile(url) {
  const p = decodeURIComponent(url.split("?")[0]);
  if (p === "/page.html") return path.join(ROOT, "scripts/bench/page.html");
  if (p === "/inbox.wf") return path.join(ROOT, "explore/examples/inbox.wf");
  if (p.startsWith("/extra/")) return path.join(EXTRA, p.slice(7));
  const f = path.join(WEB, p);
  return f.startsWith(WEB) ? f : null;
}
function startServer() {
  const srv = http.createServer((req, res) => {
    const file = resolveFile(req.url);
    if (!file || !fs.existsSync(file) || !fs.statSync(file).isFile()) { res.writeHead(404); res.end("nf"); return; }
    const st = fs.statSync(file);
    const etag = `"${st.size}-${Math.floor(st.mtimeMs)}"`;
    const headers = { "Content-Type": TYPES[path.extname(file)] || "application/octet-stream", ETag: etag, "Cache-Control": file.endsWith("page.html") ? "no-cache" : "max-age=3600", Vary: "Accept-Encoding" };
    if (req.headers["if-none-match"] === etag) { res.writeHead(304, headers); res.end(); return; }
    let body = fs.readFileSync(file);
    if (!file.endsWith("page.html") && /\bbr\b/.test(req.headers["accept-encoding"] || "")) { body = brotli(file, body); headers["Content-Encoding"] = "br"; }
    headers["Content-Length"] = body.length;
    res.writeHead(200, headers);
    res.end(body);
  });
  return new Promise((ok) => srv.listen(0, "127.0.0.1", () => ok(srv)));
}
const brSize = (file) => brotli(file, fs.readFileSync(file)).length;

// ---- browser --------------------------------------------------------------
async function loadResult(page, url, how) {
  if (how === "goto") await page.goto(url, { waitUntil: "load" });
  else await page.reload({ waitUntil: "load" });
  await page.waitForFunction("window.__result", null, { timeout: 120000 });
  const r = await page.evaluate("window.__result");
  if (!r.ok) throw new Error(url + ": " + r.error);
  return r;
}
// cold = new context (empty cache); warm = second reload in the same context
async function runScenario(browser, url, n) {
  const cold = [], warm = [];
  for (let i = 0; i < n; i++) {
    const ctx = await browser.newContext();
    const page = await ctx.newPage();
    cold.push(await loadResult(page, url, "goto"));
    await loadResult(page, url, "reload");
    warm.push(await loadResult(page, url, "reload"));
    await ctx.close();
  }
  return { cold, warm };
}
const col = (rs, k) => rs.map((r) => r[k]);

async function browserBench(port, browser, env) {
  const U = (q) => `http://127.0.0.1:${port}/page.html?${q}`;
  // sizes (brotli, as served)
  const sz = {};
  const fontFiles = {
    sans: ["LiberationSans-Regular.ttf", "LiberationSans-Bold.ttf"],
    mono: ["ShareTechMono-Regular.ttf"],
    "patrick-hand": ["PatrickHand-Regular.ttf"],
  };
  const buildSize = (dir) => ({ js: brSize(path.join(dir, "wf_wasm.js")), wasm: brSize(path.join(dir, "wf_wasm_bg.wasm")) });
  sz.svg = buildSize(path.join(WEB, "pkg/svg"));
  sz.png = buildSize(path.join(WEB, "pkg/png"));
  sz.embSans = buildSize(path.join(EXTRA, "sans"));
  sz.embPatrick = buildSize(path.join(EXTRA, "patrick-hand"));
  sz.fonts = {};
  for (const [n, fs_] of Object.entries(fontFiles)) sz.fonts[n] = fs_.map((f) => brSize(path.join(WEB, "fonts", f)));
  env.brotliBytes = sz;

  // base scenario
  console.error("base ...");
  const b = await runScenario(browser, U("s=base"), RUNS);
  const bn = { runs: RUNS };
  add("browser-init", "svg build fetch+compile+instantiate (cold)", med(col(b.cold, "svgInit")), "measured", { ...bn, notes: "import js + fetch + compile + instantiate; local server, brotli; cold = new context, empty cache" });
  add("browser-init", "svg build fetch+compile+instantiate (warm)", med(col(b.warm, "svgInit")), "measured", { ...bn, notes: "second reload, same context (HTTP cache, code cache if any)" });
  add("browser-init", "png build fetch+compile+instantiate (cold)", med(col(b.cold, "pngInit")), "measured", { ...bn, notes: "no fonts embedded" });
  add("browser-init", "png build fetch+compile+instantiate (warm)", med(col(b.warm, "pngInit")), "measured", { ...bn });
  const note = "inbox.wf, cold loads; steady = median of 50 (svg) or 15 (png) after the first";
  add("browser-render", "first svg render (clean)", med(col(b.cold, "svgFirst")), "measured", { ...bn, notes: note });
  add("browser-render", "steady svg render (clean)", med(col(b.cold, "svgSteady")), "measured", { ...bn, notes: note });
  for (const s of ["clean", "sketch"]) {
    const k = "png" + s[0].toUpperCase() + s.slice(1);
    add("browser-render", `first png render (${s})`, med(col(b.cold, k + "First")), "measured", { ...bn, notes: note + "; fonts registered before" });
    add("browser-render", `steady png render (${s})`, med(col(b.cold, k + "Steady")), "measured", { ...bn, notes: note });
  }
  const regNames = { sans: "sans (Liberation Sans R+B, 2 files)", mono: "mono", "patrick-hand": "patrick-hand", "indie-flower": "indie-flower", kalam: "kalam", "permanent-marker": "permanent-marker" };
  for (const [n, label] of Object.entries(regNames)) {
    add("font-register", `register ${label}`, med(b.cold.map((r) => r.reg[n])), "measured", { ...bn, notes: "bytes already in memory; register_font into the png build" });
  }
  const local = { svgInit: med(col(b.cold, "svgInit")) };

  // strategies
  const modes = ["embedded", "ondemand", "preload", "provided"];
  const meas = {};
  for (const style of ["clean", "sketch"]) {
    for (const mode of modes) {
      console.error(`strategy ${mode} ${style} ...`);
      const r = await runScenario(browser, U(`s=strategy&mode=${mode}&style=${style}`), RUNS);
      meas[`${mode}/${style}`] = { callCold: med(col(r.cold, "fromCall")), navCold: med(col(r.cold, "fromNav")) };
      const notes = {
        embedded: "png build with the font compiled in (extra build)",
        ondemand: "png wasm and fonts fetched at first renderPng",
        preload: "preload({png, fonts}) at page start, parallel with the svg build",
        provided: "font bytes already in a JS ArrayBuffer; their fetch time is excluded",
      }[mode];
      for (const [kind, key] of [["from-call", "fromCall"], ["from-nav", "fromNav"]]) {
        add("first-png", `${mode} ${style} ${kind} (cold)`, med(col(r.cold, key)), "measured", { runs: RUNS, notes });
        add("first-png", `${mode} ${style} ${kind} (warm)`, med(col(r.warm, key)), "measured", { runs: RUNS, notes });
      }
    }
  }

  // modelled
  const net = (bytes, mbit) => RTT + (bytes * 8) / (mbit * 1000);
  for (const mbit of LINKS) {
    for (const style of ["clean", "sketch"]) {
      const fonts = style === "clean" ? sz.fonts.sans : sz.fonts["patrick-hand"];
      const F = Math.max(...fonts.map((f) => net(f, mbit)));
      const S = net(sz.svg.js, mbit) + net(sz.svg.wasm, mbit);
      const emb = style === "clean" ? sz.embSans : sz.embPatrick;
      const P = net(sz.png.js, mbit) + net(sz.png.wasm, mbit);
      const Pe = net(emb.js, mbit) + net(emb.wasm, mbit);
      const comp = (m) => meas[`${m}/${style}`].callCold;
      const sl = local.svgInit;
      const call = {
        embedded: Pe + comp("embedded"),
        ondemand: Math.max(P, F) + comp("ondemand"),
        provided: P + comp("provided"),
        preload: Math.max(0, Math.max(P, F) - (S + sl)) + comp("ondemand"),
      };
      const nav = {
        embedded: S + sl + call.embedded,
        ondemand: S + sl + call.ondemand,
        provided: S + sl + call.provided,
        preload: Math.max(S, P, F) + sl + comp("ondemand"),
      };
      for (const mode of modes) {
        const notes = `modelled: ${RTT} ms RTT per request, brotli sizes of the served files, parallel = max, serial = sum, plus measured local compute`;
        add("first-png-modelled", `${mode} ${style} from-call @${mbit}Mbit`, call[mode], "modelled", { notes });
        add("first-png-modelled", `${mode} ${style} from-nav @${mbit}Mbit`, nav[mode], "modelled", { notes });
      }
    }
  }
}

// ---- main -----------------------------------------------------------------
const cpu = (fs.readFileSync("/proc/cpuinfo", "utf8").match(/model name\s*:\s*(.*)/) || [])[1] || os.cpus()[0].model;
const env = { date: new Date().toISOString().slice(0, 10), machine: cpu, threads: os.cpus().length, os: `${os.type()} ${os.release()}`, node: process.version, rttMs: RTT, linksMbit: LINKS, repeats: RUNS, nativeRuns: NATIVE_RUNS };

let srv, browser;
try {
  native();
  srv = await startServer();
  browser = await chromium.launch({ executablePath: CHROME, args: ["--no-sandbox"] });
  env.chromium = await browser.version();
  await browserBench(srv.address().port, browser, env);
} finally {
  if (browser) await browser.close().catch(() => {});
  if (srv) await new Promise((ok) => srv.close(ok));
}
fs.writeFileSync(path.join(ROOT, "docs/speed.json"), JSON.stringify(records, null, 1) + "\n");
fs.writeFileSync(path.join(ROOT, "docs/speed-env.json"), JSON.stringify(env, null, 1) + "\n");
console.error(`wrote ${records.length} records`);
