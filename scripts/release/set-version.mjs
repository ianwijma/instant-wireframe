// Sets the workspace version in Cargo.toml and in the wf-* entries of Cargo.lock (no cargo, no network needed).
//
//   node scripts/release/set-version.mjs <version> [repo-root]
import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { cargoVersion, parse } from "../next-version.mjs";

/** @returns {{toml: string, lock: string, pkg?: string}} the new file contents (pkg only when package.json text is given) */
export function setVersion(version, toml, lock, pkg) {
  if (!parse(version)) throw new Error(`"${version}" is not a valid semver version.`);
  const old = cargoVersion(toml);
  let n = 0;
  const newToml = toml.replace(/^(\[workspace\.package\]\s*$[\s\S]*?^version\s*=\s*)"[^"]*"/m, (_, head) => (n++, `${head}"${version}"`));
  if (n !== 1) throw new Error("Could not find the version in the [workspace.package] table of Cargo.toml.");
  // Every workspace crate (wf-*) uses version.workspace = true, so each has an entry in the lock file with the old version.
  // Except wf-testgen: it is unpublished and pins its own version in its Cargo.toml, so its lock entry must stay.
  const escaped = old.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  let m = 0;
  const newLock = lock.replace(new RegExp(`^(name = "wf-(?!testgen")[^"]+"\\r?\\nversion = )"${escaped}"`, "gm"), (_, head) => (m++, `${head}"${version}"`));
  if (m < 1) throw new Error(`Could not find any wf-* entry at version ${old} in Cargo.lock.`);
  let newPkg;
  if (pkg !== undefined) {
    let p = 0;
    newPkg = pkg.replace(/^(\s*"version"\s*:\s*)"[^"]*"/m, (_, head) => (p++, `${head}"${version}"`));
    if (p !== 1) throw new Error("Could not find the version in package.json.");
  }
  return { toml: newToml, lock: newLock, pkg: newPkg };
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const [version = "", root = path.resolve(import.meta.dirname, "..", "..")] = process.argv.slice(2);
    const files = { toml: path.join(root, "Cargo.toml"), lock: path.join(root, "Cargo.lock"), pkg: path.join(root, "package.json") };
    const out = setVersion(version, readFileSync(files.toml, "utf8"), readFileSync(files.lock, "utf8"), readFileSync(files.pkg, "utf8"));
    writeFileSync(files.toml, out.toml);
    writeFileSync(files.lock, out.lock);
    writeFileSync(files.pkg, out.pkg);
    console.log(`Set the version to ${version}`);
  } catch (error) {
    console.error(error instanceof Error ? error.message : error);
    process.exit(1);
  }
}
