//! `cargo run -j 4 -p wf-testgen` writes the generated inputs;
//! `-- --check` fails when the tree differs; `--root <dir>` overrides the repo root.

use std::path::PathBuf;
use std::process::exit;

fn main() {
    let mut check = false;
    let mut root: PathBuf = wf_testgen::default_root();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--check" => check = true,
            "--root" => root = args.next().map(PathBuf::from).unwrap_or_else(|| usage()),
            _ => usage(),
        }
    }
    if check {
        let diffs = wf_testgen::check(&root);
        if diffs.is_empty() {
            println!("wf-testgen: up to date");
            return;
        }
        for d in diffs.iter().take(30) {
            eprintln!("{}", d);
        }
        eprintln!("wf-testgen: {} difference(s); run `cargo run -p wf-testgen`", diffs.len());
        exit(1);
    }
    match wf_testgen::write(&root) {
        Ok(n) => println!("wf-testgen: {} files written or confirmed", n),
        Err(e) => {
            eprintln!("wf-testgen: {}", e);
            exit(1);
        }
    }
}

fn usage() -> ! {
    eprintln!("usage: wf-testgen [--check] [--root <dir>]");
    exit(2);
}
