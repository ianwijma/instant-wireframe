#!/usr/bin/env node
// Draws the README charts with the wf tool itself.
//   reads  docs/size-matrix.json, docs/size-matrix-extras.json, docs/speed.json
//   writes docs/charts/<name>.wf + .svg, docs/img/styles-inbox.png
// A missing input file skips the charts that need it.
//
// Usage: node scripts/charts.mjs [--speed path] [--out dir] [--img dir]
//   --speed  alternative speed.json (default docs/speed.json)
//   --out    chart output dir (default docs/charts)
//   --img    image output dir (default docs/img)
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const opt = (name, def) => {
  const i = args.indexOf(name);
  return i >= 0 ? resolve(args[i + 1]) : def;
};
const speedPath = opt('--speed', join(root, 'docs/speed.json'));
const matrixPath = join(root, 'docs/size-matrix.json');
const extrasPath = join(root, 'docs/size-matrix-extras.json');
const outDir = opt('--out', join(root, 'docs/charts'));
const imgDir = opt('--img', join(root, 'docs/img'));
const wf = join(root, 'target/release/wf');

if (!existsSync(wf)) {
  console.error(`charts: ${wf} missing, run: cargo build --release -p wf-cli`);
  process.exit(1);
}
mkdirSync(outDir, { recursive: true });
mkdirSync(imgDir, { recursive: true });

const load = (p) => {
  if (!existsSync(p)) return null;
  return JSON.parse(readFileSync(p, 'utf8'));
};

// ---------- number and text helpers ----------
const kb = (b) => (b >= 1e6 ? `${(b / 1e6).toFixed(2)} MB` : b >= 1e5 ? `${Math.round(b / 1e3)} kB` : `${(b / 1e3).toFixed(1)} kB`);
const ms = (v) => (v >= 100 ? `${Math.round(v)} ms` : v >= 10 ? `${v.toFixed(0)} ms` : `${v.toFixed(1)} ms`);
// wf: ; ends a statement, # before a space starts a comment, " toggles quotes, and a
// trailing flag-shaped word (.com) is a flag. A backslash makes any of them plain text.
const plain = (s) => String(s).replace(/\s+/g, ' ').trim();
const clean = (s) =>
  plain(s)
    .replace(/[\\;#"]/g, '\\$&')
    .replace(/(^|\s)(\.[a-z]*\d*)$/, (m, sp, w) => (w.length > 1 ? `${sp}\\${w}` : m));
const textW = (s, size) => plain(s).length * size * 0.56;

/**
 * Horizontal bar chart as wf source.
 * rows: [{label, values: [{v, text, solid}] }]  (one or more bars per row)
 * legend: [{text, solid}]
 */
function barChart({ title, subtitle, rows, legend = [] }) {
  const size = 13;
  const bars = Math.max(...rows.map((r) => r.values.length));
  const barH = bars > 1 ? 16 : 20;
  const gap = bars > 2 ? 6 : 4;
  const rowH = bars * barH + (bars - 1) * gap + (bars > 2 ? 22 : 16);
  const labelW = Math.max(...rows.map((r) => textW(r.label, size)));
  const valueW = Math.max(...rows.flatMap((r) => r.values.map((x) => textW(x.text, size)))) + 14;
  const barMax = 440;
  const x0 = Math.round(24 + labelW + 16);
  const W = Math.round(x0 + barMax + valueW + 24);
  const top = legend.length ? 120 : 92;
  const H = top + rows.length * rowH + 20;
  const max = Math.max(...rows.flatMap((r) => r.values.map((x) => x.v)), 1e-9);
  const out = [];
  out.push(`s ${W} ${H}`);
  out.push(`h 24 32 ${clean(title)} .20`);
  out.push(`t 24 58 ${clean(subtitle)} .m .${size}`);
  // legend, right aligned on the subtitle line
  // legend on its own line under the subtitle, left aligned: swatch, gap, text
  let lx = 24;
  for (const item of legend) {
    out.push(`b ${lx} 78 ${lx + 16} 92 .r2${item.solid ? ' .f' : ''}${item.dashed ? ' .d' : ''}`);
    out.push(`t ${lx + 26} 83 ${clean(item.text)} .12`);
    lx += 26 + Math.round(textW(item.text, 12)) + 28;
  }
  rows.forEach((r, i) => {
    const y = top + i * rowH;
    const cy = y + 4 + (r.values.length * barH + (r.values.length - 1) * gap) / 2 - 1;
    out.push(`t ${x0 - 12} ${Math.round(cy)} ${clean(r.label)} .r .${size}`);
    r.values.forEach((b, j) => {
      const by = y + 4 + j * (barH + gap);
      const w = Math.max(3, Math.round((b.v / max) * barMax));
      out.push(`b ${x0} ${by} ${x0 + w} ${by + barH} .r2${b.solid ? ' .f' : ''}${b.dashed ? ' .d' : ''}`);
      out.push(`t ${x0 + w + 8} ${by + barH / 2 - 1} ${clean(b.text)} .12`);
    });
  });
  out.push(`l ${x0} ${top - 6} ${x0} ${H - 14}`);
  return { src: out.join('\n') + '\n', W, H };
}

const written = [];
function emit(name, chart) {
  const wfPath = join(outDir, `${name}.wf`);
  const svgPath = join(outDir, `${name}.svg`);
  writeFileSync(wfPath, chart.src);
  execFileSync(wf, ['-f', wfPath, '-s', 'clean', '--no-config', '-o', svgPath], { stdio: ['ignore', 'ignore', 'inherit'] });
  written.push(svgPath);
  console.log(`charts: wrote ${svgPath}`);
}

// ---------- 1. browser download size ----------
function sizeChart() {
  const matrix = load(matrixPath);
  const extras = load(extrasPath);
  if (!matrix || !extras) {
    console.log(`charts: skip browser-size (missing ${!matrix ? matrixPath : extrasPath})`);
    return;
  }
  const find = (output, fonts) => matrix.find((r) => r.output === output && r.styles === 'all' && r.fonts === fonts);
  const svg = find('svg', 'none');
  const png = find('svg+png', 'none');
  const allEmb = find('svg+png', 'all-fonts');
  if (!svg || !png || !allEmb) {
    console.log('charts: skip browser-size (size-matrix.json has no all-styles rows)');
    return;
  }
  const pair = (gz, br) => [
    { v: gz, text: `gzip ${kb(gz)}` },
    { v: br, text: `brotli ${kb(br)}`, solid: true },
  ];
  const ttf = (names) => {
    const fs = names.map((n) => extras.fonts.find((f) => f.name === n));
    if (fs.some((f) => !f)) return null;
    return [fs.reduce((a, f) => a + f.ttf_gz, 0), fs.reduce((a, f) => a + f.ttf_br, 0)];
  };
  const rows = [
    { label: 'SVG build (wasm + js, 11 styles)', values: pair(svg.wasm_gz + svg.js_gz, svg.wasm_br + svg.js_br) },
    { label: 'PNG build (wasm + js, no fonts)', values: pair(png.wasm_gz + png.js_gz, png.wasm_br + png.js_br) },
  ];
  const fonts = [
    ['Font sans (Liberation R+B)', ['LiberationSans-Regular', 'LiberationSans-Bold']],
    ['Font mono (Share Tech Mono)', ['ShareTechMono-Regular']],
    ['Font patrick-hand (hand-drawn)', ['PatrickHand-Regular']],
  ];
  for (const [label, names] of fonts) {
    const p = ttf(names);
    if (p) rows.push({ label, values: pair(...p) });
  }
  rows.push({ label: 'PNG build, all fonts embedded', values: pair(allEmb.wasm_gz + allEmb.js_gz, allEmb.wasm_br + allEmb.js_br) });
  emit(
    'browser-size',
    barChart({
      title: 'Browser download size',
      subtitle: `Transfer size per file, as of ${extras.generated}. Fonts are TTF, fetched on demand.`,
      rows,
      legend: [
        { text: 'gzip', solid: false },
        { text: 'brotli', solid: true },
      ],
    }),
  );
}

// ---------- speed charts ----------
function speedCharts() {
  const speed = load(speedPath);
  if (!speed) {
    console.log(`charts: skip speed charts (missing ${speedPath})`);
    return;
  }
  const extras = load(extrasPath);
  const asOf = extras ? extras.generated : 'n/a';
  const group = (...names) => speed.filter((r) => names.includes(r.group));

  // Time to first PNG, from the renderPng call, per font strategy.
  // Per style: measured cold (local), modelled 10 Mbit, modelled 50 Mbit.
  // From-navigation and warm numbers stay in docs/speed.md.
  const strategies = [
    ['embedded', 'Embedded in wasm'],
    ['ondemand', 'Fetched on demand'],
    ['preload', 'Preloaded at page start'],
    ['provided', 'Bytes provided by page'],
  ];
  for (const style of ['clean', 'sketch']) {
    const find = (g, strat, re) => group(g).find((r) => r.name.startsWith(`${strat} ${style} from-call`) && re.test(r.name));
    const rows = [];
    for (const [strat, label] of strategies) {
      const cold = find('first-png', strat, /\(cold\)/);
      const m10 = find('first-png-modelled', strat, /@10Mbit/);
      const m50 = find('first-png-modelled', strat, /@50Mbit/);
      const values = [];
      if (cold) values.push({ v: cold.value, text: `${ms(cold.value)} measured`, solid: true });
      if (m10) values.push({ v: m10.value, text: `${ms(m10.value)} modelled, 10 Mbit` });
      if (m50) values.push({ v: m50.value, text: `${ms(m50.value)} modelled, 50 Mbit`, dashed: true });
      if (values.length) rows.push({ label, values });
    }
    if (!rows.length) {
      console.log(`charts: skip first-png-${style} (no records)`);
      continue;
    }
    emit(
      `first-png-${style}`,
      barChart({
        title: `Time to first PNG in the browser (${style})`,
        subtitle: `Milliseconds from the renderPng call, inbox.wf, svg build already loaded. As of ${asOf}.`,
        rows,
        legend: [
          { text: 'measured, local, cold', solid: true },
          { text: 'modelled, 10 Mbit', solid: false },
          { text: 'modelled, 50 Mbit', solid: false, dashed: true },
        ],
      }),
    );
  }

  const native = group('native');
  if (native.length) {
    emit(
      'native-times',
      barChart({
        title: 'Native CLI wall time',
        subtitle: `Milliseconds per whole command, median, as of ${asOf}.`,
        rows: native.map((r) => ({ label: r.name, values: [{ v: r.value, text: ms(r.value), solid: true }] })),
      }),
    );
  } else console.log('charts: skip native-times (no records)');
}

sizeChart();
speedCharts();

// ---------- styles image (PNG so viewers need no fonts) ----------
const inbox = join(root, 'examples/inbox.wf');
if (existsSync(inbox)) {
  const png = join(imgDir, 'styles-inbox.png');
  execFileSync(wf, ['-f', inbox, '-s', 'all', '--no-config', '-o', png], { stdio: ['ignore', 'ignore', 'inherit'] });
  console.log(`charts: wrote ${png}`);
} else console.log(`charts: skip styles image (missing ${inbox})`);
