//! Golden-file suite: runs the real `wf` binary on `tests/cases/**.wf` and
//! compares with `tests/expected/**`.
//!
//! RUN      cargo test -j 4 -p wf-cli --test golden -- --nocapture
//! APPROVE  WF_APPROVE=1 cargo test -j 4 -p wf-cli --test golden -- --nocapture
//! GENERATE cargo run -j 4 -p wf-testgen          (inputs of layers b c d + byte inputs)
//!
//! SPEED    plain debug `cargo test` is enough: the workspace Cargo.toml sets
//!          `[profile.test.package."*"] opt-level = 3` (and 2 for wf-core), so the `wf`
//!          binary is optimised under `cargo test` (png run: 125 ms unoptimised, ~25 ms
//!          optimised; svg run ~3 ms). No `--release` needed (same speed, slower build).
//!
//! Env: WF_GOLDEN_JOBS=<n>   worker threads (default min(8, cpus))
//!      WF_GOLDEN_FILTER=<s> only cases whose id contains s (no orphan check, no deletes)
//!      WF_PNG_THRESHOLD=<n> per-channel tolerance (default 16)
//!      WF_PNG_RATIO=<f>     max ratio of differing pixels (default 0.002)
//!
//! Manifest: `tests/cases/<layer>/cases.toml` (and `cases.gen.toml`), one table per
//! case, keyed `"<section>/<name>"`. Keys (all optional):
//!   styles = "all" | ["clean", ...]   default ["clean"]
//!   svg = true, png = false           which outputs are compared
//!   png_styles = ["clean"]            png only for these styles (default: all of `styles`)
//!   scale = 0.5                       png `-x`
//!   args = ["--seed", "3"]            extra CLI args after the runner's own; `{tmp}` = scratch dir.
//!                                     Giving -f / -s / -o here replaces the runner's own.
//!   exit = 0                          expected exit code (every run)
//!   text = false                      true: compare exit + stderr + stdout (first run) with `<name>.txt`
//!   stdin = false                     true: feed the input on stdin, no -f
//!   style_flag = true                 false: pass no -s (the file's own `style` statement decides)
//!   text_filter = "check:"            the .txt keeps only the lines containing this (long reports)
//!   out_file = "o.jpg"                the image goes to `{tmp}/o.jpg` ("-" = stdout) and that is compared
//!   config = "style: sketch"        write this `config.yaml` for the run and do not pass `--no-config`
//!                                     (put `--no-config` in `args` to show it is ignored)
//!   known_failure = "reason"        documents a bug: never approved, never fails the suite
//!                                     (turns into a failure when it starts to pass)
//! Without `text`, stderr must be empty. The runner always passes --no-config and an empty HOME.
//! Expected files: `tests/expected/<layer>/<section>/<name>.<style>.svg|png`, `<name>.txt`.
//! On failure the report is `target/golden-report/report.html`.

mod common;

use common::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

const KINDS: [&str; 4] = ["inputs", "svg", "png", "text"];
const MAX_REPORT: usize = 200;

enum Status {
    Pass,
    Fail(String),
    Known,
}

struct Item {
    ext: &'static str,
    expected: Option<Vec<u8>>,
    actual: Vec<u8>,
    note: String,
    /// path below the report's `actual/` and `expected/` dirs
    name: String,
}

struct Outcome {
    kind: &'static str,
    style: String,
    status: Status,
    write: Option<(PathBuf, Vec<u8>)>,
    item: Option<Item>,
}

impl Outcome {
    fn plain(kind: &'static str, style: &str, status: Status) -> Outcome {
        Outcome { kind, style: style.to_string(), status, write: None, item: None }
    }
}

struct Run {
    exit: i32,
    stdout: String,
    stderr: String,
    /// stdout as written (for `-o -`)
    raw: Vec<u8>,
}

fn has(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn exec(c: &Case, style: &str, ext: Option<&str>, tmp: &Path, home: &Path) -> Run {
    let subst = |s: &str| s.replace("{tmp}", &tmp.to_string_lossy());
    // `validate` must be the first argument of the command line
    let validate = c.args.first().map(String::as_str) == Some("validate");
    let mut a: Vec<String> = if validate { vec!["validate".into()] } else { vec![] };
    if c.config.is_none() {
        a.push("--no-config".into());
    }
    let mut cfg_home = home.to_path_buf();
    if let Some(text) = &c.config {
        cfg_home = tmp.join("cfg");
        let _ = fs::create_dir_all(cfg_home.join("instant-wireframe"));
        let _ = fs::write(cfg_home.join("instant-wireframe/config.yaml"), text);
    }
    if !c.stdin && !has(&c.args, "-f") {
        a.extend(["-f".into(), c.rel.clone()]);
    }
    if c.style_flag && !has(&c.args, "-s") {
        a.extend(["-s".into(), style.into()]);
    }
    match ext {
        Some(e) if !has(&c.args, "-o") => {
            match c.out_file.as_deref() {
                Some("-") => a.extend(["-o".into(), "-".into()]),
                Some(f) => a.extend(["-o".into(), tmp.join(f).to_string_lossy().into_owned()]),
                None => a.extend(["-o".into(), tmp.join(format!("out.{}", e)).to_string_lossy().into_owned()]),
            }
            if e == "png" && !has(&c.args, "-x") {
                if let Some(s) = c.scale {
                    a.extend(["-x".into(), s.to_string()]);
                }
            }
        }
        None if !validate && !has(&c.args, "-o") => {
            a.extend(["-o".into(), tmp.join("out.svg").to_string_lossy().into_owned()]);
        }
        _ => {}
    }
    a.extend(c.args.iter().skip(usize::from(validate)).map(|s| subst(s)));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_wf"));
    cmd.args(&a)
        .current_dir(cases_dir().join(&c.layer))
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", &cfg_home)
        .env("APPDATA", &cfg_home)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(if c.stdin { Stdio::piped() } else { Stdio::null() });
    let mut child = cmd.spawn().expect("cannot start wf");
    if c.stdin {
        let mut si = child.stdin.take().unwrap();
        let _ = si.write_all(&fs::read(c.wf_path()).unwrap_or_default());
    }
    let out = child.wait_with_output().expect("wf did not finish");
    let norm = |b: &[u8]| {
        mask_timings(
            &String::from_utf8_lossy(b)
                .replace(&tmp.to_string_lossy().into_owned(), "<TMP>")
                .replace(&home.to_string_lossy().into_owned(), "<HOME>")
                .replace(&root().to_string_lossy().into_owned(), "<ROOT>")
                // the OS message of a missing file differs on Windows
                .replace("The system cannot find the file specified.", "No such file or directory")
                // `wf --version` prints this crate's own version: the expected files hold `wf <VERSION>`
                .replace(concat!("wf ", env!("CARGO_PKG_VERSION")), "wf <VERSION>"),
        )
    };
    Run { exit: out.status.code().unwrap_or(-1), stdout: norm(&out.stdout), stderr: norm(&out.stderr), raw: out.stdout }
}

/// `--time` prints `parse+svg 1.23ms, raster 4.56ms, ...`: the numbers before `ms` become `<T>`.
fn mask_timings(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i].is_ascii_digit() {
            let mut j = i;
            while j < c.len() && (c[j].is_ascii_digit() || c[j] == '.') {
                j += 1;
            }
            if c.get(j) == Some(&'m') && c.get(j + 1) == Some(&'s') {
                out.push_str("<T>");
            } else {
                out.extend(&c[i..j]);
            }
            i = j;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

fn nl(s: &str) -> String {
    if s.is_empty() || s.ends_with('\n') {
        s.to_string()
    } else {
        format!("{}\n", s)
    }
}

fn text_of(r: &Run, filter: Option<&str>) -> String {
    let keep = |s: &str| -> String {
        match filter {
            None => nl(s),
            Some(f) => {
                let kept: Vec<&str> = s.lines().filter(|l| l.contains(f)).collect();
                let mut t = kept.join("\n");
                if !kept.is_empty() {
                    t.push('\n');
                }
                t
            }
        }
    };
    format!("exit: {}\n--- stderr\n{}--- stdout\n{}", r.exit, keep(&r.stderr), keep(&r.stdout))
}

// ---- png ----

fn decode(b: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let mut dec = png::Decoder::new(Cursor::new(b));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut rd = dec.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; rd.output_buffer_size().ok_or("png too large")?];
    let info = rd.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let px = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px.chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => px.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err("indexed png".into()),
    };
    Ok((info.width, info.height, rgba))
}

fn env_num<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

/// Ok(()) when equal within tolerance; Err(note, diff image) otherwise.
fn compare_png(exp: &[u8], act: &[u8]) -> Result<(), (String, Option<Vec<u8>>)> {
    let thr: i32 = env_num("WF_PNG_THRESHOLD", 16);
    let max_ratio: f64 = env_num("WF_PNG_RATIO", 0.002);
    let (ew, eh, e) = decode(exp).map_err(|m| (format!("expected png unreadable: {}", m), None))?;
    let (aw, ah, a) = decode(act).map_err(|m| (format!("actual png unreadable: {}", m), None))?;
    if (ew, eh) != (aw, ah) {
        return Err((format!("png size {}x{} (expected {}x{})", aw, ah, ew, eh), None));
    }
    let mut diff = vec![0u8; e.len()];
    let mut bad = 0usize;
    for i in 0..(ew * eh) as usize {
        let p = i * 4;
        let d = (0..4).any(|k| (e[p + k] as i32 - a[p + k] as i32).abs() > thr);
        if d {
            bad += 1;
            diff[p..p + 4].copy_from_slice(&[255, 0, 0, 255]);
        } else {
            let g = (e[p] as u16 + e[p + 1] as u16 + e[p + 2] as u16) / 3;
            let g = (255 - (255 - g) / 3) as u8;
            diff[p..p + 4].copy_from_slice(&[g, g, g, 255]);
        }
    }
    let ratio = bad as f64 / (ew as f64 * eh as f64);
    if ratio <= max_ratio {
        return Ok(());
    }
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, ew, eh);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        if let Ok(mut w) = enc.write_header() {
            let _ = w.write_image_data(&diff);
        }
    }
    Err((format!("png differs: {} px ({:.4}%) over tolerance {}", bad, ratio * 100.0, thr), Some(out)))
}

// ---- compare ----

fn first_diff(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()))
}

fn judge(c: &Case, kind: &'static str, style: &str, path: PathBuf, actual: Vec<u8>, ext: &'static str, approve: bool) -> Outcome {
    let known = c.known_failure.is_some();
    let expected = fs::read(&path).ok();
    let (ok, note) = match &expected {
        None => (false, "missing expected file (approve with WF_APPROVE=1)".to_string()),
        Some(e) if ext == "png" => match compare_png(e, &actual) {
            Ok(()) => (true, String::new()),
            Err((n, _)) => (false, n),
        },
        Some(e) if e == &actual => (true, String::new()),
        Some(e) => (false, format!("{} differs (first difference at byte {})", ext, first_diff(e, &actual))),
    };
    let tag = if style.is_empty() { String::new() } else { format!("{}.", style) };
    let name = format!("{}/{}.{}{}", c.layer, c.key, tag, ext);
    let item = Item { ext, expected: expected.clone(), actual: actual.clone(), note: note.clone(), name };
    let (status, write) = if ok {
        (Status::Pass, None)
    } else if known {
        (Status::Known, None)
    } else if approve {
        (Status::Pass, Some((path, actual)))
    } else {
        (Status::Fail(note), None)
    };
    let item = if matches!(status, Status::Fail(_)) { Some(item) } else { None };
    Outcome { kind, style: style.to_string(), status, write, item }
}

fn run_case(c: &Case, home: &Path, scratch: &Path, approve: bool, serial: usize) -> Vec<Outcome> {
    let known = c.known_failure.is_some();
    let mut outs = Vec::new();
    let mut jobs: Vec<(String, Option<&'static str>)> = Vec::new();
    if !c.svg && !c.png {
        jobs.push((c.styles[0].clone(), None));
    }
    for s in &c.styles {
        if c.svg {
            jobs.push((s.clone(), Some("svg")));
        }
        if c.png && c.png_for(s) {
            jobs.push((s.clone(), Some("png")));
        }
    }
    for (n, (style, ext)) in jobs.iter().enumerate() {
        let tmp = scratch.join(format!("c{}-{}", serial, n));
        let _ = fs::create_dir_all(&tmp);
        let run = exec(c, style, *ext, &tmp, home);
        let first_text = n == 0 && c.text;
        let kind = ext.unwrap_or("text");
        if first_text {
            outs.push(judge(c, "text", "", c.expected(None, "txt"), text_of(&run, c.text_filter.as_deref()).into_bytes(), "txt", approve));
        } else if run.exit != c.exit {
            let m = format!("exit {} (expected {}): {}", run.exit, c.exit, run.stderr.lines().next().unwrap_or(""));
            outs.push(Outcome::plain(kind, style, if known { Status::Known } else { Status::Fail(m) }));
            let _ = fs::remove_dir_all(&tmp);
            continue;
        } else if !c.text && !run.stderr.is_empty() {
            let m = format!("unexpected stderr: {}", run.stderr.lines().next().unwrap_or(""));
            outs.push(Outcome::plain(kind, style, if known { Status::Known } else { Status::Fail(m) }));
            let _ = fs::remove_dir_all(&tmp);
            continue;
        }
        if let Some(e) = ext {
            let produced = match c.out_file.as_deref() {
                Some("-") => Ok(run.raw.clone()),
                Some(f) => fs::read(tmp.join(f)),
                None => fs::read(tmp.join(format!("out.{}", e))),
            };
            match produced {
                Ok(bytes) => outs.push(judge(c, e, style, c.expected(Some(style), e), bytes, e, approve)),
                Err(_) => {
                    let m = "no output file written".to_string();
                    outs.push(Outcome::plain(e, style, if known { Status::Known } else { Status::Fail(m) }));
                }
            }
        }
        let _ = fs::remove_dir_all(&tmp);
    }
    outs
}

// ---- report ----

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Plain line diff (LCS), changed lines only, capped.
fn line_diff(a: &str, b: &str) -> String {
    let (x, y): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let cut = |l: &str| l.chars().take(200).collect::<String>();
    let mut out = Vec::new();
    if x.len() * y.len() <= 4_000_000 {
        let (n, m) = (x.len(), y.len());
        let mut t = vec![vec![0u32; m + 1]; n + 1];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                t[i][j] = if x[i] == y[j] { t[i + 1][j + 1] + 1 } else { t[i + 1][j].max(t[i][j + 1]) };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < n || j < m {
            if i < n && j < m && x[i] == y[j] {
                i += 1;
                j += 1;
            } else if j >= m || (i < n && t[i + 1][j] >= t[i][j + 1]) {
                out.push(format!("- {}", cut(x[i])));
                i += 1;
            } else {
                out.push(format!("+ {}", cut(y[j])));
                j += 1;
            }
        }
    } else {
        for i in 0..x.len().max(y.len()) {
            if x.get(i) != y.get(i) {
                out.push(format!("- {}", cut(x.get(i).unwrap_or(&""))));
                out.push(format!("+ {}", cut(y.get(i).unwrap_or(&""))));
            }
        }
    }
    let total = out.len();
    out.truncate(300);
    if total > 300 {
        out.push(format!("... {} more", total - 300));
    }
    out.join("\n")
}

fn write_report(items: &[(String, Item)], dir: &Path) {
    let _ = fs::remove_dir_all(dir);
    if items.is_empty() {
        return;
    }
    let mut html = String::from(
        "<!doctype html><meta charset=utf-8><title>wf golden report</title><style>body{font:14px sans-serif;margin:16px}\
         pre{background:#f4f4f4;padding:8px;overflow:auto;max-height:320px}.row{display:flex;gap:12px;flex-wrap:wrap}\
         figure{margin:0}img{max-width:420px;border:1px solid #ccc;background:#fff}h3{margin:24px 0 4px}</style><h1>wf golden report</h1>",
    );
    for (n, (head, it)) in items.iter().take(MAX_REPORT).enumerate() {
        let w = |sub: &str, bytes: &[u8]| -> String {
            let rel = format!("{}/{}", sub, it.name);
            let p = dir.join(&rel);
            let _ = fs::create_dir_all(p.parent().unwrap());
            let _ = fs::write(&p, bytes);
            rel.replace(' ', "%20")
        };
        html += &format!("<h3 id=f{}>{}</h3><p>{}</p><div class=row>", n, esc(head), esc(&it.note));
        let exp = it.expected.as_deref();
        match it.ext {
            "svg" | "png" => {
                if let Some(e) = exp {
                    html += &format!("<figure><figcaption>expected</figcaption><img src=\"{}\"></figure>", w("expected", e));
                }
                html += &format!("<figure><figcaption>actual</figcaption><img src=\"{}\"></figure>", w("actual", &it.actual));
                if it.ext == "png" {
                    if let Some(e) = exp {
                        if let Err((_, Some(d))) = compare_png(e, &it.actual) {
                            html += &format!("<figure><figcaption>diff</figcaption><img src=\"{}\"></figure>", w("diff", &d));
                        }
                    }
                }
                html += "</div>";
                if it.ext == "svg" {
                    if let Some(e) = exp {
                        // svg is one long line: one tag per line makes the diff readable
                        let tags = |b: &[u8]| String::from_utf8_lossy(b).replace("><", ">\n<");
                        html += &format!("<pre>{}</pre>", esc(&line_diff(&tags(e), &tags(&it.actual))));
                    }
                }
            }
            _ => {
                w("actual", &it.actual);
                html += "</div>";
                let e = exp.map(|e| String::from_utf8_lossy(e).into_owned()).unwrap_or_default();
                html += &format!("<pre>{}</pre>", esc(&line_diff(&e, &String::from_utf8_lossy(&it.actual))));
            }
        }
    }
    if items.len() > MAX_REPORT {
        html += &format!("<p>{} more failures not shown</p>", items.len() - MAX_REPORT);
    }
    let _ = fs::create_dir_all(dir);
    let _ = fs::write(dir.join("report.html"), html);
}

// ---- main ----

#[test]
fn golden() {
    let t0 = Instant::now();
    let approve = std::env::var("WF_APPROVE").is_ok_and(|v| !v.is_empty() && v != "0");
    let filter = std::env::var("WF_GOLDEN_FILTER").ok().filter(|s| !s.is_empty());
    let jobs: usize = env_num("WF_GOLDEN_JOBS", std::thread::available_parallelism().map_or(4, |n| n.get()).min(8)).max(1);
    let report_dir = target_dir().join("golden-report");
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("golden-{}", std::process::id()));
    let home = scratch.join("home");
    fs::create_dir_all(&home).unwrap();

    // layer -> kind -> [pass, fail, known]
    let mut tally: BTreeMap<String, BTreeMap<&str, [usize; 3]>> = BTreeMap::new();
    let mut failures: Vec<String> = Vec::new();
    let mut items: Vec<(String, Item)> = Vec::new();
    let bump = |t: &mut BTreeMap<String, BTreeMap<&str, [usize; 3]>>, layer: &str, kind: &str, idx: usize| {
        let k = KINDS.iter().find(|k| **k == kind).copied().unwrap_or("text");
        t.entry(layer.to_string()).or_default().entry(k).or_default()[idx] += 1;
    };

    let (all_cases, errs) = load_cases();
    for e in errs {
        failures.push(format!("manifest: {}", e));
    }
    for d in wf_testgen::check(&root()) {
        failures.push(format!("generator: {} (run `cargo run -p wf-testgen`)", d));
    }
    let cases: Vec<&Case> = all_cases.iter().filter(|c| filter.as_ref().is_none_or(|f| c.id().contains(f.as_str()))).collect();

    // run all cases on a bounded pool
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, Vec<Outcome>)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                let Some(c) = cases.get(i) else { break };
                let o = run_case(c, &home, &scratch, approve, i);
                results.lock().unwrap().push((i, o));
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|(i, _)| *i);

    let (mut written, mut known_list) = (0usize, Vec::new());
    for (i, outs) in results {
        let c = cases[i];
        let mut compares = 0;
        let mut known_hits = 0;
        let mut any_fail = false;
        for o in outs {
            let at = if o.style.is_empty() { format!("{} [{}", c.id(), o.kind) } else { format!("{} [{} {}", c.id(), o.style, o.kind) };
            compares += 1;
            match o.status {
                Status::Pass => bump(&mut tally, &c.layer, o.kind, 0),
                Status::Fail(m) => {
                    any_fail = true;
                    bump(&mut tally, &c.layer, o.kind, 1);
                    failures.push(format!("{}] {}", at, m));
                    if let Some(it) = o.item {
                        items.push((format!("{}]", at), it));
                    }
                }
                Status::Known => {
                    known_hits += 1;
                    bump(&mut tally, &c.layer, o.kind, 2);
                }
            }
            if let Some((p, bytes)) = o.write {
                fs::create_dir_all(p.parent().unwrap()).unwrap();
                fs::write(p, bytes).unwrap();
                written += 1;
            }
        }
        if let Some(reason) = &c.known_failure {
            known_list.push(format!("{}: {}", c.id(), reason));
            if known_hits == 0 && !any_fail {
                failures.push(format!("{}: known failure passes now, remove known_failure ({})", c.id(), reason));
            }
            bump(&mut tally, &c.layer, "inputs", 2);
        } else {
            bump(&mut tally, &c.layer, "inputs", 0);
        }
        let _ = compares;
    }

    // orphans: expected files nobody owns
    let mut removed = 0;
    if filter.is_none() {
        let owned: BTreeSet<PathBuf> = all_cases.iter().flat_map(|c| c.owned()).collect();
        let mut files = Vec::new();
        walk(&expected_dir(), &mut files);
        for f in files {
            if !owned.contains(&f) {
                if approve {
                    fs::remove_file(&f).unwrap();
                    removed += 1;
                } else {
                    failures.push(format!("orphan expected file: {}", f.strip_prefix(root()).unwrap_or(&f).display()));
                }
            }
        }
        if approve {
            // drop directories left empty
            let mut dirs = vec![expected_dir()];
            let mut i = 0;
            while i < dirs.len() {
                if let Ok(rd) = fs::read_dir(&dirs[i]) {
                    dirs.extend(rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()));
                }
                i += 1;
            }
            for d in dirs.iter().rev() {
                let _ = fs::remove_dir(d);
            }
        }
    }

    write_report(&items, &report_dir);
    let _ = fs::remove_dir_all(&scratch);

    // summary
    let mut s = String::new();
    s += &format!("golden: {} cases, {} jobs, {:.1}s{}\n", cases.len(), jobs, t0.elapsed().as_secs_f64(), if approve { ", APPROVE" } else { "" });
    s += &format!("{:<10} {:>12} {:>12} {:>12} {:>12}   (pass/total, known)\n", "layer", "inputs", "svg", "png", "text");
    for layer in LAYERS {
        let row = tally.get(layer).cloned().unwrap_or_default();
        s += &format!("{:<10}", layer);
        for k in KINDS {
            let [p, f, kn] = row.get(k).copied().unwrap_or_default();
            let cell = if kn > 0 { format!("{}/{}, {}k", p, p + f + kn, kn) } else { format!("{}/{}", p, p + f) };
            s += &format!(" {:>12}", cell);
        }
        s += "\n";
    }
    if approve {
        s += &format!("approved: {} file(s) written, {} orphan(s) removed\n", written, removed);
    }
    for k in &known_list {
        s += &format!("known failure: {}\n", k);
    }
    for f in failures.iter().take(30) {
        s += &format!("FAIL {}\n", f);
    }
    if failures.len() > 30 {
        s += &format!("... {} more failures\n", failures.len() - 30);
    }
    if !failures.is_empty() {
        s += &format!("report: {}\n", report_dir.join("report.html").display());
    }
    println!("{}", s);
    assert!(failures.is_empty(), "golden: {} failure(s)\n{}", failures.len(), s);
}
