//! `wf` command line. Input: argument text, -f file, or stdin.

mod config;

use std::io::{Read, Write};
use std::path::Path;
use std::process::exit;
use std::time::Instant;

fn help() -> String {
    format!(
        "wf - text in, wireframe image out

  wf \"phone; nav Inbox; btn 16 700 374 748 Send\" -o inbox.png
  wf -f screen.wf -s sketch -o screen.png
  cat screen.wf | wf -s blueprint -o -  > screen.png
  wf -f screen.wf -s all -o styles.png        every style in one image
  wf validate screen.wf                       report problems, write no image

  -f <file>    read the description from a file (default: argument, then stdin)
  -s <style>   {}, all
  -o <file>    .png or .svg; \"-\" writes to stdout (default: wf.png)
  -x <scale>   pixel scale, e.g. 2 for sharp, 0.5 for a small fast image
  --seed <n>   change the hand-drawn wobble
  --json       with validate: the report as JSON
  --items      with validate: also list every item with its rectangle
  --no-config  ignore the config file (for scripts, reproducible output)
  --time       print timings to stderr
  -V, --version  print the version
  -h, --help   this text",
        wf_core::style_names().join(", ")
    ) + &format!(
        "

wf validate [file.wf] [options] writes no image (no -o). It takes the file as its one
argument (or -f; no file reads stdin) and exits 0 when clean, 3 with only warnings,
4 with findings (overlap, outside, text-overflow, hidden), 1 on a usage or file error.
It checks the style the image uses (the first valid name of a list; for `all` the
file's own). A normal render prints the warnings on stderr in the same form.

Config: {} (YAML, one key: \"style: <name>\")
sets the default style. Order: -s, style statement in the source, config, clean.",
        config::path_from(&|k| std::env::var(k).ok(), cfg!(windows))
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "~/.config/instant-wireframe/config.yaml".to_string())
    )
}

fn fail(msg: &str) -> ! {
    eprintln!("wf: {}", msg);
    exit(1);
}

fn value(args: &[String], i: &mut usize, flag: &str) -> String {
    *i += 1;
    args.get(*i).cloned().unwrap_or_else(|| fail(&format!("{} needs a value", flag)))
}

fn number(s: &str, flag: &str) -> f64 {
    s.parse().unwrap_or_else(|_| fail(&format!("{} needs a number, got \"{}\"", flag, s)))
}

/// Reads the files named by `use`: relative to the including file, the top file's
/// directory (or the working directory when the input is not a file) for the top.
struct Files {
    top_dir: std::path::PathBuf,
}

impl wf_core::Resolve for Files {
    fn read(&self, path: &str, from: Option<&str>) -> Result<(String, String), String> {
        let dir = match from {
            Some(f) => Path::new(f).parent().map(Path::to_path_buf).unwrap_or_default(),
            None => self.top_dir.clone(),
        };
        let joined = dir.join(path);
        let src = std::fs::read_to_string(&joined).map_err(|e| {
            let text = e.to_string();
            text.split(" (os error").next().unwrap_or(&text).to_lowercase()
        })?;
        Ok((joined.to_string_lossy().replace('\\', "/"), src))
    }

    fn canonical(&self, id: &str) -> String {
        std::fs::canonicalize(id).map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| id.to_string())
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut style: Option<String> = None;
    let mut out = "wf.png".to_string();
    // `validate` must be the first argument
    let validate = args.first().map(String::as_str) == Some("validate");
    let mut positional: Vec<String> = Vec::new();
    let mut json = false;
    let mut items = false;
    let mut scale = 1.0;
    let mut scale_text = "1".to_string();
    let mut seed: Option<f64> = None;
    let mut seed_text = String::new();
    let mut file: Option<String> = None;
    let mut time = false;
    let mut no_config = false;
    let mut text: Option<String> = None;
    let mut i = usize::from(validate);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("{}", help());
                return;
            }
            "--version" | "-V" => {
                println!("wf {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "-f" => file = Some(value(&args, &mut i, "-f")),
            "-s" => style = Some(value(&args, &mut i, "-s")),
            "-o" if validate => fail("wf validate writes no image; -o is not allowed"),
            "-o" => out = value(&args, &mut i, "-o"),
            "--check" => fail("--check was removed; use `wf validate`"),
            "--json" => json = true,
            "--items" => items = true,
            "-x" => {
                scale_text = value(&args, &mut i, "-x");
                scale = number(&scale_text, "-x");
            }
            "--seed" => {
                seed_text = value(&args, &mut i, "--seed");
                seed = Some(number(&seed_text, "--seed"));
            }
            "--time" => time = true,
            "--no-config" => no_config = true,
            k if validate => positional.push(k.to_string()),
            k => {
                text = Some(match text {
                    None => k.to_string(),
                    Some(t) => format!("{} {}", t, k),
                })
            }
        }
        i += 1;
    }

    if (json || items) && !validate {
        fail("--json and --items need `wf validate`");
    }
    if validate {
        if positional.len() > 1 {
            fail(&format!("wf validate takes one file, got {}", positional.len()));
        }
        if let Some(p) = positional.pop() {
            if file.is_some() {
                fail("wf validate: give the file once, as an argument or with -f");
            }
            file = Some(p);
        }
    }
    let t0 = Instant::now();
    let src = match (&file, text) {
        (Some(f), _) => std::fs::read_to_string(f).unwrap_or_else(|e| fail(&format!("{}: {}", f, e))),
        (None, Some(t)) => t,
        (None, None) => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s).unwrap_or_else(|e| fail(&format!("stdin: {}", e)));
            s
        }
    };
    let files = Files { top_dir: file.as_deref().and_then(|f| Path::new(f).parent()).map(Path::to_path_buf).unwrap_or_default() };
    let config_style = if no_config || style.is_some() { None } else { config::load_style(&wf_core::style_names()) };
    let style = config::effective_style(
        style.as_deref(),
        config_style.is_some() && wf_core::parse(&src).style.is_some(),
        config_style.as_deref(),
    );
    let mut opt_warnings: Vec<wf_core::Warning> = Vec::new();
    let at = wf_core::limits::At::NONE;
    // a seed that is not a finite number is dropped (the default seed is used)
    let seed = match seed {
        Some(s) if !s.is_finite() => {
            wf_core::limits::warn_d(
                &mut opt_warnings,
                &at,
                format!("--seed: you entered {}, using default", wf_core::limits::shorten(&seed_text)),
                "",
                "",
                Some("use a finite number".to_string()),
            );
            None
        }
        s => s,
    };
    // validate writes no image
    if validate {
        run_check(&src, file.as_deref(), &files, style.as_deref(), opt_warnings, json, items);
    }
    let doc = wf_core::parse_with(&src, file.as_deref(), &files);
    let res = wf_core::render_auto_doc(&doc, style.as_deref(), seed, None);
    let t1 = Instant::now();
    let svg_out = out.ends_with(".svg");
    if !svg_out {
        scale = wf_core::limits::clamp_scale(scale, &scale_text, &at, &mut opt_warnings);
        scale = wf_core::limits::fit_pixels(res.width, res.height, scale, &at, &mut opt_warnings);
    }
    // the warnings as rustc-style blocks on stderr (a plain line for the ones without a place)
    opt_warnings.extend(res.warnings.iter().cloned());
    if !opt_warnings.is_empty() {
        let mut d = wf_core::diagnostics(&opt_warnings, &doc.sources, &doc.order);
        for x in d.iter_mut().filter(|x| x.file.is_none() && x.line > 0) {
            x.file = file.clone();
        }
        let color = std::io::IsTerminal::is_terminal(&std::io::stderr()) && std::env::var_os("NO_COLOR").is_none();
        eprint!("{}", wf_core::format_all(&d, color));
    }

    let data: Vec<u8> = if svg_out {
        res.svg.clone().into_bytes()
    } else {
        let fonts = wf_core::FontSet::new();
        wf_core::render_png(&res.svg, scale, &fonts).unwrap_or_else(|e| fail(&e))
    };
    let t2 = Instant::now();
    if out == "-" {
        let mut so = std::io::stdout().lock();
        so.write_all(&data).and_then(|_| so.flush()).unwrap_or_else(|e| fail(&format!("stdout: {}", e)));
    } else {
        std::fs::write(&out, &data).unwrap_or_else(|e| fail(&format!("{}: {}", out, e)));
        let abs = std::path::absolute(Path::new(&out)).unwrap_or_else(|_| Path::new(&out).to_path_buf());
        println!("{}", abs.display());
    }
    if time {
        eprintln!(
            "parse+svg {:.2}ms, raster {:.2}ms, {}x{}",
            (t1 - t0).as_secs_f64() * 1e3,
            (t2 - t1).as_secs_f64() * 1e3,
            res.width,
            res.height
        );
    }
}

/// Prints the validate report and exits with its code (0 clean, 3 warnings, 4 findings).
fn run_check(
    src: &str,
    name: Option<&str>,
    files: &Files,
    style: Option<&str>,
    mut opt_warnings: Vec<wf_core::Warning>,
    json: bool,
    items: bool,
) -> ! {
    let doc = wf_core::parse_with(src, name, files);
    // one style is checked: the first valid name of a list (the image's first
    // tile), the document's own for `all`. Unknown names in a list are warnings.
    let style = match style {
        Some("all") | None => "",
        Some(s) if s.contains(',') => {
            let valid = wf_core::style_names();
            let mut first = "";
            for name in s.split(',').map(str::trim) {
                if valid.contains(&name) {
                    if first.is_empty() {
                        first = name;
                    }
                } else {
                    let msg = format!("unknown style \"{}\"; valid: {}", name, valid.join(", "));
                    let help = wf_core::diagnostic::did_you_mean(name, valid.iter().copied());
                    wf_core::limits::warn_d(&mut opt_warnings, &wf_core::limits::At::NONE, msg, "", "", help);
                }
            }
            first
        }
        Some(s) => s,
    };
    let fonts = wf_core::FontSet::new();
    let measure = |t: &str, fam: &str, size: f64, bold: bool| fonts.text_width(t, fam, size, bold);
    let glyphs = |t: &str, fam: &str, bold: bool| (fonts.resolved_family(fam, bold), fonts.missing_glyphs(t, fam, bold));
    let mut report = wf_core::check_with(&doc, style, Some(&measure), Some(&glyphs));
    report.add_warnings(opt_warnings);
    report.name = name.map(String::from);
    // the summary line stays last
    // colour only on a terminal, and never with NO_COLOR
    let color = std::io::IsTerminal::is_terminal(&std::io::stdout()) && std::env::var_os("NO_COLOR").is_none();
    let text = if json {
        report.json() + "\n"
    } else if items {
        report.items_text() + &report.text_color(color)
    } else {
        report.text_color(color)
    };
    print!("{}", text);
    exit(report.exit_code());
}
