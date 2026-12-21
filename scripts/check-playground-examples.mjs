// Runs every playground example through `wf validate --no-config` in all 11 styles.
// Every example must start with a "# ..." comment, give exit 0 and no warning in every style.
// Usage: node scripts/check-playground-examples.mjs [path-to-wf]   (default target/release/wf)
import { spawnSync } from "node:child_process";
import { fileURLToPath, pathToFileURL } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const wf = process.argv[2] || path.join(root, "target/release/wf");
const { EXAMPLES } = await import(pathToFileURL(path.join(root, "web/playground/examples.js")).href);
const STYLES = ["clean", "sketch", "drawn", "blueprint", "dark", "whiteboard", "notebook", "terminal", "blocks", "spec", "bold"];

let bad = 0;
const ids = new Set();
for (const ex of EXAMPLES) {
  const fail = (msg) => { bad++; console.log(`FAIL ${ex.id}: ${msg}`); };
  if (ids.has(ex.id)) fail("duplicate id");
  ids.add(ex.id);
  if (!ex.src.startsWith("# ")) fail("first line is not a comment");
  for (const style of STYLES) {
    const r = spawnSync(wf, ["validate", "--json", "--no-config", "-s", style], { input: ex.src, encoding: "utf8" });
    let rep;
    try { rep = JSON.parse(r.stdout); } catch { fail(`${style}: no JSON (exit ${r.status}) ${r.stderr}`); continue; }
    if (r.status !== 0) {
      const f = rep.findings.map((x) => `line ${x.line} ${x.kind}: ${x.msg}`);
      const w = rep.warnings.map((x) => `line ${x.line} warning: ${x.msg}`);
      fail(`${style}: exit ${r.status}\n    ${[...f, ...w].join("\n    ")}`);
    }
  }
}
console.log(`${EXAMPLES.length} examples x ${STYLES.length} styles: ${bad === 0 ? "all clean" : bad + " failures"}`);
process.exit(bad === 0 ? 0 : 1);
