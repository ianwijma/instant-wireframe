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

  -f <file>    read the description from a file (default: argument, then stdin)
  -s <style>   {}, all
  -o <file>    .png or .svg; \"-\" writes to stdout (default: wf.png)
  -x <scale>   pixel scale, e.g. 2 for sharp, 0.5 for a small fast image
  --seed <n>   change the hand-drawn wobble
  --time       print timings to stderr
  --no-config  ignore the config file (for scripts, reproducible output)
  -h, --help   this text

Config: {} (YAML, one key: \"style: <name>\")
sets the default style. Order: -s, style statement in the source, config, clean.",
        wf_core::style_names().join(", "),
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut style: Option<String> = None;
    let mut out = "wf.png".to_string();
    let mut scale = 1.0;
    let mut seed: Option<f64> = None;
    let mut file: Option<String> = None;
    let mut time = false;
    let mut no_config = false;
    let mut text: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("{}", help());
                return;
            }
            "-f" => file = Some(value(&args, &mut i, "-f")),
            "-s" => style = Some(value(&args, &mut i, "-s")),
            "-o" => out = value(&args, &mut i, "-o"),
            "-x" => scale = number(&value(&args, &mut i, "-x"), "-x"),
            "--seed" => seed = Some(number(&value(&args, &mut i, "--seed"), "--seed")),
            "--time" => time = true,
            "--no-config" => no_config = true,
            k => {
                text = Some(match text {
                    None => k.to_string(),
                    Some(t) => format!("{} {}", t, k),
                })
            }
        }
        i += 1;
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
    let config_style = if no_config || style.is_some() { None } else { config::load_style(&wf_core::style_names()) };
    let eff = config::effective_style(
        style.as_deref(),
        config_style.is_some() && wf_core::parse(&src).style.is_some(),
        config_style.as_deref(),
    );
    let res = wf_core::render_auto(&src, eff.as_deref(), seed, None);
    let t1 = Instant::now();
    for w in &res.warnings {
        eprintln!("warning: {}", w);
    }

    let data: Vec<u8> = if out.ends_with(".svg") {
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
