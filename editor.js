// Plain textarea editor with an overlay: line numbers, light colouring, caret line.
// The textarea holds the text and the caret; a <pre> behind it (same font, same
// metrics, no wrapping) paints the colours. Both move together on scroll.
// If the overlay is ever missing or wrong, the textarea alone is still a full editor.

import { KNOWN_COMMANDS } from "./reference.js";

const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
const span = (cls, s) => `<i class="${cls}">${esc(s)}</i>`;
const FLAG = /^\.[a-z0-9]+$/;
const NUM = /^-?\d+(\.\d+)?,?$/;
const SIZE = /^\d+x\d+$/i;

// Words other than the command: split at | and mark a leading * (the active part).
function plainWord(w) {
  return w
    .split("|")
    .map((part) => (part.startsWith("*") ? span("st", "*") + esc(part.slice(1)) : esc(part)))
    .join(span("pu", "|"));
}

/** One source line to HTML. Exported for tests. */
export function highlightLine(line) {
  let out = "";
  let i = 0;
  const n = line.length;
  let first = true; // next word is the command
  let blank = true; // nothing yet in this statement
  let inQuote = false;
  while (i < n) {
    const ch = line[i];
    if (ch === "\\") {
      out += esc(line.slice(i, i + 2));
      i += 2;
      blank = first = false;
      continue;
    }
    if (!inQuote && ch === ";") {
      out += span("pu", ";");
      i++;
      first = blank = true;
      continue;
    }
    if (!inQuote && ch === "#" && (blank || i + 1 >= n || /\s/.test(line[i + 1]))) {
      out += span("cm", line.slice(i));
      break;
    }
    if (/\s/.test(ch)) {
      out += ch;
      i++;
      continue;
    }
    let j = i;
    while (j < n && !/\s/.test(line[j]) && (inQuote || line[j] !== ";")) {
      if (line[j] === "\\") j++;
      else if (line[j] === '"') inQuote = !inQuote;
      j++;
    }
    j = Math.min(j, n);
    const w = line.slice(i, j);
    const lower = w.toLowerCase();
    if (first) {
      out += span(KNOWN_COMMANDS.has(lower) || SIZE.test(w) ? "kw" : "un", w);
      first = false;
    } else if (FLAG.test(w)) out += span("fl", w);
    else if (NUM.test(w)) out += span("nu", w);
    else out += plainWord(w);
    blank = false;
    i = j;
  }
  return out;
}

export function createEditor({ textarea, layer, pre, band, marks, gutter, onChange, onCaret }) {
  const ta = textarea;
  const LH = 20;
  let tabFree = false;
  let lineCount = 0;
  let warnLines = new Set();

  function paint() {
    const lines = ta.value.split("\n");
    pre.innerHTML = lines.map(highlightLine).join("\n") + "\n";
    if (lines.length !== lineCount || gutter.dataset.stale) {
      lineCount = lines.length;
      paintGutter();
    }
    layer.style.height = `${Math.max(lines.length, 1) * LH + 52}px`;
  }

  function paintGutter() {
    delete gutter.dataset.stale;
    let h = "";
    for (let k = 1; k <= lineCount; k++) h += `<span${warnLines.has(k) ? ' class="warn"' : ""}>${k}</span>`;
    gutter.innerHTML = h;
  }

  function paintMarks() {
    marks.innerHTML = [...warnLines].map((k) => `<div class="mk" style="top:${(k - 1) * LH}px"></div>`).join("");
    gutter.dataset.stale = "1";
    paintGutter();
  }

  function caretLine() {
    return ta.value.slice(0, ta.selectionStart).split("\n").length;
  }

  function paintCaret() {
    const k = caretLine();
    band.style.transform = `translateY(${(k - 1) * LH}px)`;
    band.hidden = document.activeElement !== ta;
    onCaret?.(k, ta.selectionStart - ta.value.lastIndexOf("\n", ta.selectionStart - 1));
  }

  function sync() {
    layer.style.transform = `translate(${-ta.scrollLeft}px, ${-ta.scrollTop}px)`;
    gutter.style.transform = `translateY(${-ta.scrollTop}px)`;
  }

  function replace(start, end, text, selStart, selEnd) {
    ta.focus();
    ta.setSelectionRange(start, end);
    // insertText keeps the browser's undo stack; setRangeText is the fallback.
    if (!document.execCommand("insertText", false, text)) {
      ta.setRangeText(text, start, end, "end");
      ta.dispatchEvent(new Event("input", { bubbles: true }));
    }
    ta.setSelectionRange(selStart, selEnd);
  }

  // Applies fn to every line touched by the selection.
  function mapLines(fn) {
    const v = ta.value;
    const s = ta.selectionStart;
    let e = ta.selectionEnd;
    if (e > s && v[e - 1] === "\n") e--;
    const from = v.lastIndexOf("\n", s - 1) + 1;
    let to = v.indexOf("\n", e);
    if (to < 0) to = v.length;
    const lines = v.slice(from, to).split("\n");
    const next = fn(lines);
    const text = next.join("\n");
    const delta0 = next[0].length - lines[0].length;
    replace(from, to, text, Math.max(from, s + delta0), ta.selectionEnd + (text.length - (to - from)));
  }

  ta.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      tabFree = true;
      return;
    }
    if (e.key === "Tab" && !e.ctrlKey && !e.metaKey && !e.altKey) {
      if (tabFree) return; // Esc, then Tab leaves the editor
      e.preventDefault();
      const multi = ta.value.slice(ta.selectionStart, ta.selectionEnd).includes("\n");
      if (!e.shiftKey && !multi) replace(ta.selectionStart, ta.selectionEnd, "  ", ta.selectionStart + 2, ta.selectionStart + 2);
      else if (e.shiftKey) mapLines((ls) => ls.map((l) => l.replace(/^ {1,2}/, "")));
      else mapLines((ls) => ls.map((l) => "  " + l));
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key === "/") {
      e.preventDefault();
      mapLines((ls) => {
        const body = ls.filter((l) => l.trim());
        const all = body.length && body.every((l) => /^\s*# ?/.test(l));
        return ls.map((l) => (!l.trim() ? l : all ? l.replace(/^(\s*)# ?/, "$1") : "# " + l));
      });
    }
  });
  ta.addEventListener("blur", () => {
    tabFree = false;
    band.hidden = true;
  });
  ta.addEventListener("input", () => {
    paint();
    paintCaret();
    onChange?.();
  });
  ta.addEventListener("scroll", sync, { passive: true });
  for (const ev of ["keyup", "click", "focus", "select"]) ta.addEventListener(ev, paintCaret);
  document.addEventListener("selectionchange", () => {
    if (document.activeElement === ta) paintCaret();
  });

  paint();
  paintCaret();

  return {
    get value() {
      return ta.value;
    },
    set value(v) {
      ta.value = v;
      ta.scrollTop = ta.scrollLeft = 0;
      paint();
      paintCaret();
      sync();
    },
    /** Lines (1-based) to mark in the gutter and behind the text. */
    setMarks(lines) {
      const next = new Set(lines);
      if (next.size === warnLines.size && [...next].every((k) => warnLines.has(k))) return;
      warnLines = next;
      paintMarks();
    },
    goToLine(k) {
      const lines = ta.value.split("\n");
      k = Math.min(Math.max(k, 1), lines.length);
      const start = lines.slice(0, k - 1).reduce((a, l) => a + l.length + 1, 0);
      ta.focus();
      ta.setSelectionRange(start, start + lines[k - 1].length);
      const top = (k - 1) * LH;
      if (top < ta.scrollTop || top > ta.scrollTop + ta.clientHeight - LH * 2) ta.scrollTop = Math.max(0, top - ta.clientHeight / 2);
      paintCaret();
    },
    /** Adds a line after the caret line and puts the caret at its end. */
    insertLine(text) {
      const v = ta.value;
      const at = v.indexOf("\n", ta.selectionStart);
      const pos = at < 0 ? v.length : at;
      const lead = v === "" || v.endsWith("\n") ? "" : "\n";
      const body = at < 0 ? lead + text : "\n" + text;
      replace(pos, pos, body, pos + body.length, pos + body.length);
    },
    focus: () => ta.focus(),
  };
}
