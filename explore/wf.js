/* instant-wireframe exploration prototype.
 * Text in, SVG string out. No dependencies; runs in Node, Bun and the browser.
 * Not the final tool: it exists to test syntax ideas, styles, layering and speed. */
(function (root) {
  'use strict';

  const SANS = "Inter, 'Liberation Sans', Arial, sans-serif";
  const MONO = "'Share Tech Mono', 'DejaVu Sans Mono', monospace";

  const BASE = {
    bg: '#ffffff', surface: '#ffffff', ink: '#2b2f36', sw: 1.5, strong: '#e9ecf0', mute: '#a3a9b3',
    accent: '#2563eb', btnText: '#ffffff', font: SANS, fs: 1, rough: 0, double: false, hachure: false,
    radius: 6, grid: null, upper: false, dims: false, blocks: false, weight: 400, dim: 0.45,
  };

  const STYLES = {
    clean: { desc: 'Neutral and professional. The default.' },
    sketch: { desc: 'Hand-drawn pen on paper. Says "this is a draft".', bg: '#fbf8f1', surface: '#fbf8f1', ink: '#33312e', sw: 1.6, rough: 1.6, double: true, hachure: true, strong: '#cfc8b8', mute: '#9b958a', accent: '#e4572e', font: "'Patrick Hand', 'Comic Sans MS', cursive", fs: 1.15, radius: 0 },
    drawn: { desc: 'The classic whiteboard-app look: wobbly black lines, rounded corners, hatched fills.', ink: '#1e1e1e', sw: 1.7, rough: 2.1, double: true, hachure: true, strong: '#b8c4d6', mute: '#8a8f98', accent: '#1971c2', font: "'Indie Flower', 'Comic Sans MS', cursive", fs: 1.12, radius: 9 },
    blueprint: { desc: 'White lines on blue with a grid. Technical feel.', bg: '#1d4f91', surface: '#1d4f91', ink: '#eaf2ff', sw: 1.2, strong: '#3566a8', mute: '#8fb3e6', accent: '#ffd166', btnText: '#1d4f91', font: MONO, fs: 0.92, radius: 0, upper: true, grid: { type: 'lines', step: 20, color: '#2c5fa5' }, dim: 0.55 },
    dark: { desc: 'Clean style for dark-mode products.', bg: '#15171c', surface: '#1b1e25', ink: '#d8dce4', strong: '#2a2f3a', mute: '#5d6470', accent: '#7c9cff', btnText: '#0d1017', radius: 8, dim: 0.6 },
    whiteboard: { desc: 'Thick marker strokes. Workshop feel.', bg: '#fdfdfd', surface: '#fdfdfd', ink: '#1e3a8a', sw: 3, rough: 1.3, strong: '#dbe4f5', mute: '#94a3b8', accent: '#dc2626', font: "'Permanent Marker', 'Comic Sans MS', cursive", fs: 0.95, radius: 0 },
    notebook: { desc: 'Pencil on dot-grid paper. Soft and informal.', bg: '#fffef8', surface: '#fffef8', ink: '#55585e', sw: 1.1, rough: 1.1, double: true, hachure: true, strong: '#c4c4c4', mute: '#a9abb0', accent: '#2a6fdb', font: "Kalam, 'Comic Sans MS', cursive", fs: 1.05, radius: 0, grid: { type: 'dots', step: 16, color: '#c9c9c9' } },
    terminal: { desc: 'Green on black, monospace. Fits dev tools and READMEs.', bg: '#0b0f0b', surface: '#0b0f0b', ink: '#39ff7a', sw: 1, strong: '#123a1f', mute: '#1f8a45', accent: '#39ff7a', btnText: '#0b0f0b', font: MONO, fs: 0.92, radius: 0, dim: 0.6 },
    blocks: { desc: 'Grey blocks, text shown as bars. Layout only, no reading.', bg: '#eef0f3', surface: '#ffffff', ink: '#9aa1ac', sw: 0, strong: '#d3d7dd', mute: '#c3c8d0', accent: '#6b7280', blocks: true, radius: 8 },
    spec: { desc: 'Thin lines plus rulers and sizes on every box. Best for AI feedback.', ink: '#4b5563', sw: 1, accent: '#d6249f', radius: 0, dims: true },
    bold: { desc: 'Heavy black lines. Stays readable as a tiny thumbnail.', ink: '#000000', sw: 3.5, strong: '#dddddd', mute: '#777777', accent: '#000000', radius: 10, fs: 1.08, weight: 700 },
  };

  const PRESETS = { phone: [390, 844], tablet: [820, 1180], desktop: [1440, 900], laptop: [1280, 800], watch: [198, 242], square: [600, 600] };

  // op -> number of coordinates it takes
  const BOX = ['b', 'i', 'o', 'av', 'p', 'l', 'a', 'btn', 'in', 'search', 'chk', 'radio', 'tog', 'slider', 'prog', 'list', 'card', 'video', 'seg', 'sel', 'chip', 'badge', 'modal', 'sheet', 'toast', 'table', 'side', 'ico', 'chart', 'kbd', 'nav', 'tabs', 'status'];
  const POINT = ['t', 'n', 'h'];
  const ALIAS = { box: 'b', img: 'i', text: 't', line: 'l', arrow: 'a', note: 'n', input: 'in', button: 'btn', avatar: 'av', toggle: 'tog', check: 'chk', para: 'p' };
  const NUM = /^\s*,?\s*(-?\d+(?:\.\d+)?)(?=[\s,]|$)/;

  function statements(src) {
    const out = [];
    let cur = '', q = false;
    for (let i = 0; i < src.length; i++) {
      const ch = src[i];
      if (ch === '"') { q = !q; cur += ch; continue; }
      if (!q && ch === '#') { while (i < src.length && src[i] !== '\n') i++; i--; continue; }
      if (!q && (ch === '\n' || ch === ';')) { out.push(cur); cur = ''; continue; }
      cur += ch;
    }
    out.push(cur);
    return out.map((s) => s.trim()).filter(Boolean);
  }

  function parse(src) {
    const doc = { w: 390, h: 844, gx: 0, gy: 0, style: null, items: [], warnings: [] };
    let z = 0;
    for (const st of statements(src)) {
      const m = st.match(/^(\S+)\s*(.*)$/s);
      let op = m[1].toLowerCase();
      let rest = m[2];
      op = ALIAS[op] || op;
      const size = op.match(/^(\d+)x(\d+)$/);
      if (size) { doc.w = +size[1]; doc.h = +size[2]; continue; }
      if (PRESETS[op]) { [doc.w, doc.h] = PRESETS[op]; continue; }
      const nums = [];
      const want = BOX.includes(op) ? 4 : POINT.includes(op) || op === 'g' || op === 's' ? 2 : op === 'dim' || op === 'blur' || op === 'z' ? 1 : 0;
      let r = rest;
      while (nums.length < want) { const n = r.match(NUM); if (!n) break; nums.push(+n[1]); r = r.slice(n[0].length); }
      if (op === 's') { if (nums.length === 2) { doc.w = nums[0]; doc.h = nums[1]; } continue; }
      if (op === 'g') { if (nums.length === 2) { doc.gx = nums[0]; doc.gy = nums[1]; } continue; }
      if (op === 'z') { z = nums[0] || 0; continue; }
      if (op === 'style') { doc.style = rest.trim(); continue; }
      if (want === 4 && nums.length !== 4) { nums.length = 0; r = rest; } // all four or docked
      else if (want === 2 && nums.length !== 2 && POINT.includes(op)) { doc.warnings.push(`"${st}": needs x y`); continue; }
      if (want === 0 && op !== 'dim' && op !== 'blur') { doc.warnings.push(`"${st}": unknown command "${op}"`); continue; }
      // trailing .flags
      const flags = {};
      let iz = z, num = null, rad = null;
      let words = r.trim().split(/\s+/).filter(Boolean);
      while (words.length && /^\.[a-z]*\d*$/.test(words[words.length - 1]) && words[words.length - 1].length > 1) {
        const f = words.pop().slice(1);
        let mm;
        if ((mm = f.match(/^z(\d+)$/))) iz = +mm[1];
        else if ((mm = f.match(/^r(\d+)$/))) rad = +mm[1];
        else if (/^\d+$/.test(f)) num = +f;
        else flags[f] = true;
      }
      let label = words.join(' ');
      if (/^".*"$/s.test(label)) label = label.slice(1, -1);
      doc.items.push({ op, nums, label, flags, num, rad, z: iz, n: doc.items.length });
    }
    return doc;
  }

  function mulberry(a) {
    return function () {
      a |= 0; a = (a + 0x6d2b79f5) | 0;
      let t = Math.imul(a ^ (a >>> 15), 1 | a);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }

  const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  const f1 = (v) => Math.round(v * 10) / 10;
  const partsOf = (label) => (label ? label.split('|').map((p) => p.trim()) : []).map((p) => ({ on: p[0] === '*', t: p.replace(/^\*/, '') }));

  function render(src, opts) {
    opts = opts || {};
    const doc = typeof src === 'string' ? parse(src) : src;
    const name = opts.style || doc.style || 'clean';
    const st = Object.assign({}, BASE, STYLES[name] || {});
    const W = doc.w, H = doc.h;
    const pad = opts.pad != null ? opts.pad : st.dims ? 38 : 20;
    const uid = opts.id || name;
    const rnd = mulberry(opts.seed || 7);
    const jit = (a) => (rnd() - 0.5) * 2 * a * st.rough;
    let out = [];
    const defs = [];
    const dimsOut = [];
    const lineInk = st.blocks ? st.mute : st.ink;
    const shapeInk = st.blocks ? 'none' : st.ink;

    const strokeAttr = (c, sw, dash) => `fill="none" stroke="${c}" stroke-width="${sw}" stroke-linecap="round" stroke-linejoin="round"${dash ? ` stroke-dasharray="${dash}"` : ''}`;
    const seg = (x1, y1, x2, y2) => {
      if (!st.rough) return `M${f1(x1)} ${f1(y1)}L${f1(x2)} ${f1(y2)}`;
      const len = Math.hypot(x2 - x1, y2 - y1) || 1, a = Math.min(1, len / 60);
      const nx = -(y2 - y1) / len, ny = (x2 - x1) / len, bow = jit(1.6 * a);
      return `M${f1(x1 + jit(a))} ${f1(y1 + jit(a))}Q${f1((x1 + x2) / 2 + nx * bow + jit(a))} ${f1((y1 + y2) / 2 + ny * bow + jit(a))} ${f1(x2 + jit(a))} ${f1(y2 + jit(a))}`;
    };
    const L = (x1, y1, x2, y2, o) => {
      o = o || {};
      const c = o.stroke || lineInk, sw = o.sw || st.sw || 1.5;
      let d = seg(x1, y1, x2, y2);
      if (st.rough && st.double) d += seg(x1, y1, x2, y2);
      out.push(`<path d="${d}" ${strokeAttr(c, sw, o.dash)}/>`);
    };
    const R = (x1, y1, x2, y2, o) => {
      o = o || {};
      const fill = o.fill || 'none', stroke = o.stroke === undefined ? shapeInk : o.stroke;
      const w = x2 - x1, h = y2 - y1;
      const r = Math.max(0, Math.min(o.r != null ? o.r : st.radius, w / 2, h / 2));
      const sw = o.sw || st.sw;
      if (st.rough) {
        if (fill !== 'none') {
          if (st.hachure && !o.solid && r < h / 3) {
            let d = '';
            for (let k = 6; k < w + h; k += 6) {
              const ax = k <= w ? x1 + k : x2, ay = k <= w ? y1 : y1 + k - w;
              const bx = k <= h ? x1 : x1 + k - h, by = k <= h ? y1 + k : y2;
              d += seg(ax, ay, bx, by);
            }
            out.push(`<path d="${d}" ${strokeAttr(fill, 1)}/>`);
          } else out.push(`<rect x="${f1(x1)}" y="${f1(y1)}" width="${f1(w)}" height="${f1(h)}"${r ? ` rx="${f1(r)}"` : ''} fill="${fill}"${o.op ? ` opacity="${o.op}"` : ''}/>`);
        }
        if (stroke !== 'none' && sw) {
          let d = '';
          const pt = (x, y, a) => `${f1(x + jit(a))} ${f1(y + jit(a))}`;
          const edge = (xa, ya, xb, yb) => `Q${pt((xa + xb) / 2, (ya + yb) / 2, 1.4)} ${pt(xb, yb, 0.7)}`;
          for (let p = 0; p < (st.double ? 2 : 1); p++) {
            if (r > 1) d += `M${pt(x1 + r, y1, 0.7)}${edge(x1 + r, y1, x2 - r, y1)}Q${pt(x2, y1, 0.5)} ${pt(x2, y1 + r, 0.7)}${edge(x2, y1 + r, x2, y2 - r)}Q${pt(x2, y2, 0.5)} ${pt(x2 - r, y2, 0.7)}${edge(x2 - r, y2, x1 + r, y2)}Q${pt(x1, y2, 0.5)} ${pt(x1, y2 - r, 0.7)}${edge(x1, y2 - r, x1, y1 + r)}Q${pt(x1, y1, 0.5)} ${pt(x1 + r, y1, 0.9)}`;
            else d += seg(x1, y1, x2, y1) + seg(x2, y1, x2, y2) + seg(x2, y2, x1, y2) + seg(x1, y2, x1, y1);
          }
          out.push(`<path d="${d}" ${strokeAttr(stroke, sw, o.dash)}/>`);
        }
        return;
      }
      const s = stroke !== 'none' && sw ? ` stroke="${stroke}" stroke-width="${sw}"${o.dash ? ` stroke-dasharray="${o.dash}"` : ''}` : '';
      out.push(`<rect x="${f1(x1)}" y="${f1(y1)}" width="${f1(w)}" height="${f1(h)}"${r ? ` rx="${f1(r)}"` : ''} fill="${fill}"${s}${o.op ? ` opacity="${o.op}"` : ''}/>`);
    };
    const E = (cx, cy, rx, ry, o) => {
      o = o || {};
      const fill = o.fill || 'none', stroke = o.stroke === undefined ? shapeInk : o.stroke, sw = o.sw || st.sw;
      const s = stroke !== 'none' && sw ? ` stroke="${stroke}" stroke-width="${sw}"` : '';
      const passes = st.rough && st.double && stroke !== 'none' ? 2 : 1;
      for (let p = 0; p < passes; p++) {
        const rot = st.rough ? ` transform="rotate(${f1(jit(4))} ${f1(cx)} ${f1(cy)})"` : '';
        out.push(`<ellipse cx="${f1(cx + jit(0.8))}" cy="${f1(cy + jit(0.8))}" rx="${f1(Math.max(0.5, rx + jit(1)))}" ry="${f1(Math.max(0.5, ry + jit(1)))}" fill="${p ? 'none' : fill}"${s}${rot}/>`);
      }
    };
    // y is the vertical centre of the text line
    const T = (x, y, s, o) => {
      if (s == null || s === '') return;
      o = o || {};
      s = String(s);
      if (st.upper) s = s.toUpperCase();
      const size = (o.size || 14) * st.fs, anchor = o.anchor || 'start', color = o.color || st.ink;
      if (st.blocks) {
        const w = Math.max(size, s.length * size * 0.5), h = size * 0.55;
        const x0 = anchor === 'middle' ? x - w / 2 : anchor === 'end' ? x - w : x;
        out.push(`<rect x="${f1(x0)}" y="${f1(y - h / 2)}" width="${f1(w)}" height="${f1(h)}" rx="${f1(h / 2)}" fill="${color}"/>`);
        return;
      }
      out.push(`<text x="${f1(x)}" y="${f1(y + size * 0.35)}" font-size="${f1(size)}" text-anchor="${anchor}" fill="${color}"${o.bold ? ' font-weight="700"' : ''}>${esc(s)}</text>`);
    };
    const greek = (x1, y1, x2, y2, gap) => {
      gap = gap || Math.max(9, 13 * st.fs);
      const n = Math.max(1, Math.floor((y2 - y1) / gap));
      for (let i = 0; i < n; i++) {
        const y = y1 + gap * (i + 0.5);
        L(x1, y, i === n - 1 && n > 1 ? x1 + (x2 - x1) * 0.6 : x2, y, { stroke: st.mute, sw: st.blocks ? 5 : Math.max(1.5, st.sw) });
      }
    };
    const cross = (x1, y1, x2, y2) => { L(x1, y1, x2, y2, { stroke: st.mute, sw: 1 }); L(x2, y1, x1, y2, { stroke: st.mute, sw: 1 }); };
    const chevron = (x, y, dir, c) => {
      const s = 4;
      if (dir === 'down') { L(x - s, y - s / 2, x, y + s / 2, { stroke: c }); L(x, y + s / 2, x + s, y - s / 2, { stroke: c }); }
      else if (dir === 'left') { L(x + s / 2, y - s, x - s / 2, y, { stroke: c }); L(x - s / 2, y, x + s / 2, y + s, { stroke: c }); }
      else { L(x - s / 2, y - s, x + s / 2, y, { stroke: c }); L(x + s / 2, y, x - s / 2, y + s, { stroke: c }); }
    };

    const sx = doc.gx ? W / doc.gx : 1, sy = doc.gy ? H / doc.gy : 1;
    let top = 0, bot = H;
    const dock = (it) => {
      switch (it.op) {
        case 'status': return [0, top, W, (top += 44)];
        case 'nav': return [0, top, W, (top += 52)];
        case 'tabs': return [0, (bot -= 72), W, bot + 72];
        case 'kbd': return [0, (bot -= 260), W, bot + 260];
        case 'sheet': return [0, H * 0.55, W, H];
        case 'modal': { const w = Math.min(W - 48, 340), h = 190; return [(W - w) / 2, (H - h) / 2, (W + w) / 2, (H + h) / 2]; }
        case 'toast': { const w = Math.min(W - 64, 320); return [(W - w) / 2, bot - 60, (W + w) / 2, bot - 16]; }
        default: return null;
      }
    };

    const items = doc.items.slice().sort((a, b) => a.z - b.z || a.n - b.n);
    for (const it of items) {
      const F = it.flags, parts = partsOf(it.label);
      if (it.op === 'dim') { out.push(`<rect x="0" y="0" width="${W}" height="${H}" fill="#000" opacity="${it.nums[0] != null ? it.nums[0] / 100 : st.dim}"/>`); continue; }
      if (it.op === 'blur') {
        const id = `bl-${uid}-${defs.length}`;
        defs.push(`<filter id="${id}" x="0" y="0" width="${W}" height="${H}" filterUnits="userSpaceOnUse"><feGaussianBlur stdDeviation="${it.nums[0] != null ? it.nums[0] : 4}"/></filter>`);
        out = [`<g filter="url(#${id})"><rect x="0" y="0" width="${W}" height="${H}" fill="${st.bg}"/>${out.join('')}</g>`];
        continue;
      }
      if (POINT.includes(it.op)) {
        const x = it.nums[0] * sx, y = it.nums[1] * sy;
        const size = it.num || (it.op === 'h' ? 24 : it.op === 'n' ? 12 : 15);
        const anchor = F.c ? 'middle' : F.r ? 'end' : 'start';
        T(x, y + (size * st.fs) / 2, it.label, { size, anchor, bold: F.b || it.op === 'h', color: it.op === 'n' ? st.accent : F.m ? st.mute : st.ink });
        continue;
      }
      let box;
      if (it.nums.length === 4) box = [it.nums[0] * sx, it.nums[1] * sy, it.nums[2] * sx, it.nums[3] * sy];
      else box = dock(it);
      if (!box) { doc.warnings.push(`"${it.op} ${it.label}": needs x1 y1 x2 y2`); continue; }
      const line = it.op === 'l' || it.op === 'a';
      let [x1, y1, x2, y2] = box;
      if (!line) { if (x1 > x2) [x1, x2] = [x2, x1]; if (y1 > y2) [y1, y2] = [y2, y1]; }
      const w = x2 - x1, h = y2 - y1, cx = (x1 + x2) / 2, cy = (y1 + y2) / 2;
      const dash = F.d ? '6 4' : undefined, r = it.rad != null ? it.rad : undefined;
      const fillOf = () => (F.f ? st.strong : F.o || st.blocks ? st.surface : 'none');
      switch (it.op) {
        case 'b': R(x1, y1, x2, y2, { fill: fillOf(), dash, r, solid: F.o }); T(cx, cy, it.label, { anchor: 'middle' }); break;
        case 'i': case 'video':
          R(x1, y1, x2, y2, { fill: st.blocks ? st.strong : fillOf(), dash, r });
          if (!st.blocks) cross(x1, y1, x2, y2);
          if (it.op === 'video') { const s = Math.min(w, h) * 0.14; E(cx, cy, s * 1.6, s * 1.6, { fill: st.surface }); out.push(`<path d="M${f1(cx - s * 0.5)} ${f1(cy - s * 0.8)}L${f1(cx + s * 0.9)} ${f1(cy)}L${f1(cx - s * 0.5)} ${f1(cy + s * 0.8)}Z" fill="${st.ink}"/>`); }
          else if (it.label && !st.blocks) { const tw = it.label.length * 7.5 * st.fs + 12; out.push(`<rect x="${f1(cx - tw / 2)}" y="${f1(cy - 10)}" width="${f1(tw)}" height="20" fill="${st.bg}"/>`); T(cx, cy, it.label, { anchor: 'middle', size: 13, color: st.mute }); }
          break;
        case 'o': case 'av': E(cx, cy, w / 2, h / 2, { fill: F.f || it.op === 'av' ? st.strong : 'none' }); T(cx, cy, it.label, { anchor: 'middle', size: Math.min(14, h * 0.4), bold: true }); break;
        case 'p': greek(x1, y1, x2, y2); break;
        case 'l': L(x1, y1, x2, y2, { dash }); break;
        case 'a': {
          L(x1, y1, x2, y2, { dash, stroke: F.n ? st.accent : undefined });
          const ang = Math.atan2(y2 - y1, x2 - x1), s = 9;
          for (const d of [-0.45, 0.45]) L(x2, y2, x2 - s * Math.cos(ang + d), y2 - s * Math.sin(ang + d), { stroke: F.n ? st.accent : undefined });
          break;
        }
        case 'btn':
          if (F.s) { R(x1, y1, x2, y2, { r, stroke: st.blocks ? 'none' : st.accent, fill: st.blocks ? st.strong : 'none' }); T(cx, cy, it.label, { anchor: 'middle', bold: true, color: st.accent }); }
          else { R(x1, y1, x2, y2, { r, fill: st.accent, stroke: st.blocks ? 'none' : st.accent, solid: true }); T(cx, cy, it.label, { anchor: 'middle', bold: true, color: st.btnText }); }
          break;
        case 'in': R(x1, y1, x2, y2, { r, fill: st.blocks ? st.surface : 'none' }); T(x1 + 12, cy, it.label, { color: st.mute }); break;
        case 'search': R(x1, y1, x2, y2, { r: h / 2, fill: st.blocks ? st.surface : 'none' }); E(x1 + h / 2 + 2, cy - 1, 5, 5, { stroke: lineInk }); L(x1 + h / 2 + 6, cy + 3, x1 + h / 2 + 10, cy + 7); T(x1 + h / 2 + 18, cy, it.label || 'Search', { color: st.mute }); break;
        case 'chk': case 'radio': {
          const s = Math.min(h, 18), on = F.on || (it.label[0] === '*');
          if (it.op === 'chk') { R(x1, cy - s / 2, x1 + s, cy + s / 2, { r: 3, fill: st.blocks && on ? st.accent : 'none', stroke: lineInk }); if (on) { L(x1 + s * 0.22, cy, x1 + s * 0.42, cy + s * 0.22, { stroke: st.accent, sw: Math.max(2, st.sw) }); L(x1 + s * 0.42, cy + s * 0.22, x1 + s * 0.8, cy - s * 0.25, { stroke: st.accent, sw: Math.max(2, st.sw) }); } }
          else { E(x1 + s / 2, cy, s / 2, s / 2, { stroke: lineInk }); if (on) E(x1 + s / 2, cy, s / 4, s / 4, { fill: st.accent, stroke: 'none' }); }
          T(x1 + s + 9, cy, it.label.replace(/^\*/, ''));
          break;
        }
        case 'tog': {
          const on = F.on || it.label[0] === '*', tw = 38, th = 22;
          T(x1, cy, it.label.replace(/^\*/, ''));
          R(x2 - tw, cy - th / 2, x2, cy + th / 2, { r: th / 2, fill: on ? st.accent : st.strong, stroke: st.blocks ? 'none' : on ? st.accent : st.ink, solid: true });
          E(on ? x2 - th / 2 : x2 - tw + th / 2, cy, th / 2 - 3.5, th / 2 - 3.5, { fill: st.surface, stroke: 'none' });
          break;
        }
        case 'slider': { const px = x1 + (w * (it.num != null ? it.num : 50)) / 100; L(x1, cy, x2, cy, { stroke: st.mute, sw: 3 }); L(x1, cy, px, cy, { stroke: st.accent, sw: 3 }); E(px, cy, 8, 8, { fill: st.surface, stroke: lineInk }); break; }
        case 'prog': { const px = x1 + (w * (it.num != null ? it.num : 50)) / 100; R(x1, y1, x2, y2, { r: h / 2, fill: st.strong, stroke: 'none', solid: true }); R(x1, y1, px, y2, { r: h / 2, fill: st.accent, stroke: 'none', solid: true }); break; }
        case 'list': {
          const rows = parts.length ? parts : Array.from({ length: it.num || 4 }, () => null), rh = h / rows.length;
          rows.forEach((p, i) => {
            const ry = y1 + rh * i;
            if (st.blocks) R(x1, ry + 3, x2, ry + rh - 3, { fill: st.surface });
            if (p) T(x1 + 14, ry + rh / 2, p.t, { bold: p.on }); else greek(x1 + 14, ry + rh / 2 - 12, x2 - 60, ry + rh / 2 + 12, 12);
            chevron(x2 - 16, ry + rh / 2, 'right', st.mute);
            if (!st.blocks) L(x1, ry + rh, x2, ry + rh, { stroke: st.mute, sw: 1 });
          });
          break;
        }
        case 'card': {
          const ih = h * 0.55;
          R(x1, y1, x2, y2, { fill: st.surface, r: r != null ? r : st.radius * 1.5, solid: true });
          R(x1, y1, x2, y1 + ih, { fill: st.strong, r: 0, stroke: st.blocks ? 'none' : undefined });
          if (!st.blocks) cross(x1, y1, x2, y1 + ih);
          T(x1 + 12, y1 + ih + 18, it.label || 'Title', { bold: true });
          greek(x1 + 12, y1 + ih + 32, x2 - 12, y2 - 8, 12);
          break;
        }
        case 'seg': {
          const cw = w / (parts.length || 1);
          R(x1, y1, x2, y2, { r, fill: st.blocks ? st.strong : 'none' });
          parts.forEach((p, i) => {
            if (p.on) R(x1 + cw * i, y1, x1 + cw * (i + 1), y2, { r, fill: st.accent, stroke: st.blocks ? 'none' : st.accent, solid: true });
            else if (i && !parts[i - 1].on && !st.blocks) L(x1 + cw * i, y1, x1 + cw * i, y2, { sw: 1 });
            T(x1 + cw * (i + 0.5), cy, p.t, { anchor: 'middle', size: 13, color: p.on ? st.btnText : st.ink, bold: p.on });
          });
          break;
        }
        case 'sel': R(x1, y1, x2, y2, { r, fill: st.blocks ? st.surface : 'none' }); T(x1 + 12, cy, it.label); chevron(x2 - 16, cy, 'down'); break;
        case 'chip': R(x1, y1, x2, y2, { r: h / 2, fill: F.f || st.blocks ? st.strong : 'none' }); T(cx, cy, it.label, { anchor: 'middle', size: 12 }); break;
        case 'badge': R(x1, y1, x2, y2, { r: h / 2, fill: st.accent, stroke: 'none', solid: true }); T(cx, cy, it.label, { anchor: 'middle', size: 11, bold: true, color: st.btnText }); break;
        case 'modal': {
          const btns = parts.slice(2), bh = btns.length ? 46 : 0;
          R(x1, y1, x2, y2, { fill: st.surface, r: r != null ? r : st.radius * 2, solid: true, stroke: st.blocks ? 'none' : undefined });
          T(cx, y1 + 30, parts[0] ? parts[0].t : '', { anchor: 'middle', size: 17, bold: true });
          if (parts[1] && parts[1].t) T(cx, y1 + 58, parts[1].t, { anchor: 'middle', size: 13, color: st.mute }); else greek(x1 + 24, y1 + 50, x2 - 24, y2 - bh - 12);
          if (btns.length) {
            L(x1, y2 - bh, x2, y2 - bh, { stroke: st.mute, sw: 1 });
            const bw = w / btns.length;
            btns.forEach((p, i) => { if (i) L(x1 + bw * i, y2 - bh, x1 + bw * i, y2, { stroke: st.mute, sw: 1 }); T(x1 + bw * (i + 0.5), y2 - bh / 2, p.t, { anchor: 'middle', bold: p.on, color: st.accent }); });
          }
          break;
        }
        case 'sheet':
          R(x1, y1, x2, y2 + 20, { fill: st.surface, r: r != null ? r : 16, solid: true, stroke: st.blocks ? 'none' : undefined });
          R(cx - 20, y1 + 8, cx + 20, y1 + 13, { r: 3, fill: st.mute, stroke: 'none', solid: true });
          T(cx, y1 + 36, it.label, { anchor: 'middle', size: 16, bold: true });
          break;
        case 'toast': R(x1, y1, x2, y2, { r: h / 2, fill: st.ink, stroke: 'none', solid: true }); T(cx, cy, it.label, { anchor: 'middle', size: 13, color: st.bg }); break;
        case 'table': {
          const cols = parts.length || 3, rows = (it.num || 4) + 1, cw = w / cols, rh = h / rows;
          R(x1, y1, x2, y2, { r: 0, fill: st.blocks ? st.surface : 'none' });
          R(x1, y1, x2, y1 + rh, { r: 0, fill: st.strong });
          for (let i = 1; i < rows; i++) L(x1, y1 + rh * i, x2, y1 + rh * i, { stroke: st.mute, sw: 1 });
          for (let c = 0; c < cols; c++) {
            if (c && !st.blocks) L(x1 + cw * c, y1, x1 + cw * c, y2, { stroke: st.mute, sw: 1 });
            T(x1 + cw * c + 10, y1 + rh / 2, parts[c] ? parts[c].t : '', { size: 12, bold: true });
            for (let i = 1; i < rows; i++) L(x1 + cw * c + 10, y1 + rh * (i + 0.5), x1 + cw * c + 10 + (cw - 20) * (0.4 + rnd() * 0.5), y1 + rh * (i + 0.5), { stroke: st.mute, sw: st.blocks ? 5 : 2 });
          }
          break;
        }
        case 'side': {
          R(x1, y1, x2, y2, { r: 0, fill: st.surface, solid: true, stroke: 'none' });
          L(x2, y1, x2, y2, { sw: 1 });
          parts.forEach((p, i) => { const ry = y1 + 12 + i * 40; if (p.on) R(x1 + 8, ry, x2 - 8, ry + 34, { fill: st.strong, stroke: 'none', solid: true }); R(x1 + 18, ry + 9, x1 + 34, ry + 25, { r: 4, stroke: p.on ? st.accent : lineInk, fill: st.blocks ? st.mute : 'none' }); T(x1 + 44, ry + 17, p.t, { size: 13, bold: p.on, color: p.on ? st.accent : st.ink }); });
          break;
        }
        case 'ico': R(x1, y1, x2, y2, { r: Math.min(w, h) * 0.22, fill: st.blocks ? st.mute : 'none' }); if (!st.blocks) E(cx, cy, w * 0.2, h * 0.2); break;
        case 'chart': {
          const n = it.num || 6, bw = (w - 16) / n;
          for (let i = 0; i < n; i++) { const bh = (h - 12) * (0.25 + rnd() * 0.7); R(x1 + 12 + bw * i, y2 - bh, x1 + 8 + bw * (i + 1) - 4, y2, { r: 0, fill: i === n - 2 ? st.accent : st.strong, solid: i === n - 2 }); }
          L(x1, y1, x1, y2); L(x1, y2, x2, y2);
          break;
        }
        case 'kbd': {
          R(x1, y1, x2, y2, { r: 0, fill: st.strong, stroke: 'none', solid: true });
          L(x1, y1, x2, y1, { sw: 1 });
          const rows = [10, 9, 7, 3], kh = (h - 30) / 4;
          rows.forEach((n, ri) => { const span = ri === 3 ? w - 12 : (w - 12) * (n / 10), kw = span / n, ox = x1 + 6 + (w - 12 - span) / 2; for (let k = 0; k < n; k++) { const wide = ri === 3 && k === 1; const kx = ri === 3 ? ox + [0, span * 0.22, span * 0.78][k] : ox + kw * k; const kwid = ri === 3 ? (wide ? span * 0.56 : span * 0.22) : kw; R(kx + 3, y1 + 8 + kh * ri + 3, kx + kwid - 3, y1 + 8 + kh * (ri + 1) - 3, { r: 5, fill: st.surface, sw: 1, solid: true }); } });
          break;
        }
        case 'nav':
          R(x1, y1, x2, y2, { r: 0, fill: st.surface, stroke: 'none', solid: true });
          L(x1, y2, x2, y2, { sw: 1 });
          T(cx, cy, parts[0] ? parts[0].t : '', { anchor: 'middle', size: 16, bold: true });
          if (parts[1] && parts[1].t) { chevron(x1 + 16, cy, 'left', st.accent); T(x1 + 26, cy, parts[1].t, { color: st.accent }); }
          if (parts[2] && parts[2].t) T(x2 - 16, cy, parts[2].t, { anchor: 'end', color: st.accent });
          break;
        case 'tabs': {
          const cw = w / (parts.length || 1);
          R(x1, y1, x2, y2, { r: 0, fill: st.surface, stroke: 'none', solid: true });
          L(x1, y1, x2, y1, { sw: 1 });
          parts.forEach((p, i) => { const tx = x1 + cw * (i + 0.5), c = p.on ? st.accent : st.blocks ? st.mute : st.ink; R(tx - 11, y1 + 12, tx + 11, y1 + 34, { r: 6, stroke: st.blocks ? 'none' : c, fill: st.blocks ? c : p.on && !st.rough ? st.strong : 'none' }); T(tx, y1 + 48, p.t, { anchor: 'middle', size: 10.5, color: c, bold: p.on }); });
          break;
        }
        case 'status':
          T(x1 + 24, cy, it.label || '9:41', { size: 13, bold: true });
          R(x2 - 46, cy - 6, x2 - 22, cy + 6, { r: 3, sw: 1, stroke: lineInk }); R(x2 - 44, cy - 4, x2 - 30, cy + 4, { r: 1.5, fill: lineInk, stroke: 'none', solid: true });
          for (let i = 0; i < 4; i++) R(x2 - 76 + i * 5, cy + 5 - (i + 1) * 2.6, x2 - 73 + i * 5, cy + 5, { r: 0.5, fill: lineInk, stroke: 'none', solid: true });
          break;
      }
      if (st.dims && it.nums.length === 4 && !line) dimsOut.push(`<text x="${f1(x1 + 3)}" y="${f1(y1 + 10)}" font-size="8.5" font-family="${MONO}" fill="${st.accent}">${Math.round(x1)},${Math.round(y1)} ${Math.round(w)}×${Math.round(h)}</text>`);
    }

    // assemble
    const cw = W + pad * 2, ch = H + pad * 2;
    let bgGrid = '';
    if (st.grid) {
      const g = st.grid, id = `g-${uid}`;
      defs.push(g.type === 'dots'
        ? `<pattern id="${id}" width="${g.step}" height="${g.step}" patternUnits="userSpaceOnUse"><circle cx="1" cy="1" r="1" fill="${g.color}"/></pattern>`
        : `<pattern id="${id}" width="${g.step}" height="${g.step}" patternUnits="userSpaceOnUse"><path d="M${g.step} 0H0V${g.step}" fill="none" stroke="${g.color}" stroke-width="1"/></pattern>`);
      bgGrid = `<rect width="${cw}" height="${ch}" fill="url(#${id})"/>`;
    }
    defs.push(`<clipPath id="c-${uid}"><rect x="0" y="0" width="${W}" height="${H}" rx="${st.radius * 2}"/></clipPath>`);
    let rulers = '';
    if (st.dims) {
      for (let x = 0; x <= W; x += 50) rulers += `<path d="M${x} -4V${x % 100 ? -8 : -12}" stroke="${st.accent}" stroke-width="1"/>` + (x % 100 ? '' : `<text x="${x}" y="-16" font-size="9" text-anchor="middle" fill="${st.accent}" font-family="${MONO}">${x}</text>`);
      for (let y = 0; y <= H; y += 50) rulers += `<path d="M-4 ${y}H${y % 100 ? -8 : -12}" stroke="${st.accent}" stroke-width="1"/>` + (y % 100 ? '' : `<text x="-15" y="${y + 3}" font-size="9" text-anchor="end" fill="${st.accent}" font-family="${MONO}">${y}</text>`);
    }
    const frame = st.blocks ? '' : `<rect x="0" y="0" width="${W}" height="${H}" rx="${st.radius * 2}" fill="none" stroke="${st.ink}" stroke-width="${Math.max(1, st.sw)}"/>`;
    const inner = `<rect width="${cw}" height="${ch}" fill="${st.bg}"/>${bgGrid}<g transform="translate(${pad} ${pad})" font-family="${st.font}" font-weight="${st.weight}"><g clip-path="url(#c-${uid})">${out.join('')}</g>${frame}${dimsOut.join('')}${rulers}</g>`;
    const scale = opts.scale || 1;
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${f1(cw * scale)}" height="${f1(ch * scale)}" viewBox="0 0 ${cw} ${ch}"><defs>${defs.join('')}</defs>${inner}</svg>`;
    return { svg, width: cw, height: ch, warnings: doc.warnings, style: name };
  }

  // every style side by side in one image
  function sheet(src, opts) {
    opts = opts || {};
    const names = opts.styles || Object.keys(STYLES), cols = opts.cols || Math.min(names.length, names.length > 10 ? 6 : 5), gap = 16, cap = 30;
    const tiles = names.map((n, i) => render(src, { style: n, seed: opts.seed, id: n + i }));
    const tw = Math.max(...tiles.map((t) => t.width)), th = Math.max(...tiles.map((t) => t.height));
    const rows = Math.ceil(names.length / cols);
    const W = cols * (tw + gap) + gap, H = rows * (th + cap + gap) + gap;
    let body = `<rect width="${W}" height="${H}" fill="#e7e9ee"/>`;
    tiles.forEach((t, i) => {
      const x = gap + (i % cols) * (tw + gap), y = gap + Math.floor(i / cols) * (th + cap + gap);
      body += `<text x="${x + 2}" y="${y + 20}" font-family="${SANS}" font-size="17" font-weight="700" fill="#1f2937">${i + 1}. ${names[i]}</text>`;
      body += t.svg.replace('<svg ', `<svg x="${x}" y="${y + cap}" `);
    });
    const scale = opts.scale || 1;
    return { svg: `<svg xmlns="http://www.w3.org/2000/svg" width="${W * scale}" height="${H * scale}" viewBox="0 0 ${W} ${H}">${body}</svg>`, width: W, height: H, warnings: tiles[0].warnings };
  }

  const api = { render, sheet, parse, STYLES, PRESETS, COMMANDS: BOX.concat(POINT, ['dim', 'blur', 'z', 'g', 's', 'style']) };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.WF = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
