#!/usr/bin/env node
/* Prototype CLI for the exploration. Input: argument text, -f file, or stdin. */
'use strict';
const fs = require('fs');
const path = require('path');
const wf = require('./wf.js');

const HELP = `wf - text in, wireframe image out (exploration prototype)

  wf "phone; nav Inbox; btn 16 700 374 748 Send" -o inbox.png
  wf -f screen.wf -s sketch -o screen.png
  cat screen.wf | wf -s blueprint -o -  > screen.png
  wf -f screen.wf -s all -o styles.png        every style in one image

  -f <file>    read the description from a file (default: argument, then stdin)
  -s <style>   ${Object.keys(wf.STYLES).join(', ')}, all
  -o <file>    .png or .svg; "-" writes to stdout (default: wf.png)
  -x <scale>   pixel scale, e.g. 2 for sharp, 0.5 for a small fast image
  --seed <n>   change the hand-drawn wobble
  --time       print timings to stderr`;

const a = process.argv.slice(2);
const o = { style: undefined, out: 'wf.png', scale: 1 };
let text = null;
for (let i = 0; i < a.length; i++) {
  const k = a[i];
  if (k === '-h' || k === '--help') { console.log(HELP); process.exit(0); }
  else if (k === '-f') o.file = a[++i];
  else if (k === '-s') o.style = a[++i];
  else if (k === '-o') o.out = a[++i];
  else if (k === '-x') o.scale = +a[++i];
  else if (k === '--seed') o.seed = +a[++i];
  else if (k === '--time') o.time = true;
  else text = text == null ? k : text + ' ' + k;
}

const t0 = process.hrtime.bigint();
const src = o.file ? fs.readFileSync(o.file, 'utf8') : text != null ? text : fs.readFileSync(0, 'utf8');
const many = o.style && o.style.includes(',') ? o.style.split(',') : undefined; // "-s sketch,drawn" compares styles
const res = o.style === 'all' || many ? wf.sheet(src, { seed: o.seed, styles: many }) : wf.render(src, { style: o.style, seed: o.seed });
const t1 = process.hrtime.bigint();
for (const w of res.warnings) console.error('warning: ' + w);

let data;
if (o.out.endsWith('.svg')) data = res.svg;
else {
  const { Resvg } = require('@resvg/resvg-js');
  const dir = path.join(__dirname, 'fonts');
  const fontFiles = fs.readdirSync(dir).filter((f) => f.endsWith('.ttf')).map((f) => path.join(dir, f));
  for (const f of ['liberation/LiberationSans-Regular.ttf', 'liberation/LiberationSans-Bold.ttf', 'dejavu/DejaVuSansMono.ttf']) {
    const p = '/usr/share/fonts/truetype/' + f;
    if (fs.existsSync(p)) fontFiles.push(p);
  }
  // system font scanning is the slowest step by far, so it stays off
  const r = new Resvg(res.svg, { font: { fontFiles, loadSystemFonts: false, defaultFontFamily: 'Liberation Sans' }, fitTo: { mode: 'zoom', value: o.scale } });
  data = r.render().asPng();
}
const t2 = process.hrtime.bigint();
if (o.out === '-') process.stdout.write(data);
else { fs.writeFileSync(o.out, data); console.log(path.resolve(o.out)); }
if (o.time) console.error(`parse+svg ${Number(t1 - t0) / 1e6}ms, raster ${Number(t2 - t1) / 1e6}ms, ${res.width}x${res.height}`);
