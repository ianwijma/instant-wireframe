/* In-process speed of each way to turn the SVG into a PNG. Run: node bench/bench.js */
'use strict';
const fs = require('fs');
const path = require('path');
const wf = require('../wf.js');

const root = path.join(__dirname, '..');
const fontFiles = fs.readdirSync(path.join(root, 'fonts')).map((f) => path.join(root, 'fonts', f))
  .concat(['/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf', '/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf']);
const ms = (t) => Number(process.hrtime.bigint() - t) / 1e6;
const med = (a) => a.slice().sort((x, y) => x - y)[Math.floor(a.length / 2)];
async function time(label, n, fn) {
  const t0 = process.hrtime.bigint();
  await fn();
  const first = ms(t0);
  const runs = [];
  for (let i = 0; i < n; i++) { const t = process.hrtime.bigint(); await fn(); runs.push(ms(t)); }
  console.log(`${label.padEnd(44)} first ${first.toFixed(1).padStart(8)} ms   warm ${med(runs).toFixed(1).padStart(7)} ms`);
}

(async () => {
  const cases = { 'inbox/clean': ['inbox', 'clean'], 'inbox/sketch': ['inbox', 'sketch'], 'modal+blur/clean': ['modal', 'clean'] };
  for (const [name, [file, style]] of Object.entries(cases)) {
    const src = fs.readFileSync(path.join(root, 'examples', file + '.wf'), 'utf8');
    const { svg } = wf.render(src, { style });
    console.log(`\n== ${name}  (${src.length} chars in, ${svg.length} chars SVG)`);
    await time('text -> SVG (no image)', 50, () => wf.render(src, { style }));

    const { Resvg } = require('@resvg/resvg-js');
    await time('resvg-js, bundled fonts', 20, () => new Resvg(svg, { font: { fontFiles, loadSystemFonts: false } }).render().asPng());
    await time('resvg-js, bundled fonts, 0.5x', 20, () => new Resvg(svg, { font: { fontFiles, loadSystemFonts: false }, fitTo: { mode: 'zoom', value: 0.5 } }).render().asPng());
    await time('resvg-js, scan system fonts', 3, () => new Resvg(svg, { font: { loadSystemFonts: true } }).render().asPng());

    const sharp = require('sharp');
    await time('sharp (librsvg)', 20, () => sharp(Buffer.from(svg)).png().toBuffer());
    await time('sharp (librsvg), fast png', 20, () => sharp(Buffer.from(svg)).png({ compressionLevel: 1 }).toBuffer());

    const canvas = require('@napi-rs/canvas');
    await time('@napi-rs/canvas (Skia)', 20, async () => { const img = await canvas.loadImage(Buffer.from(svg)); const c = canvas.createCanvas(img.width, img.height); c.getContext('2d').drawImage(img, 0, 0); return c.toBuffer('image/png'); });
  }

  try {
    const { chromium } = require('playwright');
    const svg = wf.render(fs.readFileSync(path.join(root, 'examples/inbox.wf'), 'utf8'), { style: 'clean' }).svg;
    console.log('\n== headless Chromium (inbox/clean)');
    let browser, page;
    const t0 = process.hrtime.bigint();
    browser = await chromium.launch();
    page = await browser.newPage({ viewport: { width: 430, height: 884 } });
    await page.setContent(svg);
    await page.screenshot();
    console.log(`${'launch + first screenshot'.padEnd(44)} first ${ms(t0).toFixed(1).padStart(8)} ms`);
    await time('screenshot, browser kept open', 10, async () => { await page.setContent(svg); await page.screenshot(); });
    await browser.close();
  } catch (e) { console.log('chromium skipped: ' + e.message.split('\n')[0]); }
})();
