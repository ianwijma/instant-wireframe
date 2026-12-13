//! Runs the built `wf` binary with XDG_CONFIG_HOME pointing at a temp dir.
//! Styles are told apart by their background colour in the SVG.

use std::path::PathBuf;
use std::process::{Command, Output};

const CLEAN: &str = "#ffffff";
const SKETCH: &str = "#fbf8f1";
const DARK: &str = "#15171c";

struct Env {
    dir: PathBuf,
}

impl Env {
    fn new(name: &str, config: Option<&str>) -> Env {
        let dir = std::env::temp_dir().join(format!("wf-config-test-{}-{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("instant-wireframe")).unwrap();
        if let Some(c) = config {
            std::fs::write(dir.join("instant-wireframe/config.yaml"), c).unwrap();
        }
        Env { dir }
    }

    /// Renders `src` to an SVG file, returns (svg text, stderr).
    fn run(&self, src: &str, extra: &[&str]) -> (String, String) {
        let src_path = self.dir.join("in.wf");
        let out_path = self.dir.join("out.svg");
        std::fs::write(&src_path, src).unwrap();
        let o: Output = Command::new(env!("CARGO_BIN_EXE_wf"))
            .env("XDG_CONFIG_HOME", &self.dir)
            .env_remove("APPDATA")
            .args(["-f", src_path.to_str().unwrap(), "-o", out_path.to_str().unwrap()])
            .args(extra)
            .output()
            .unwrap();
        assert!(o.status.success(), "wf failed: {}", String::from_utf8_lossy(&o.stderr));
        (std::fs::read_to_string(&out_path).unwrap(), String::from_utf8_lossy(&o.stderr).into_owned())
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

const SRC: &str = "phone; btn 16 700 374 748 Send";

#[test]
fn no_config_is_clean() {
    let e = Env::new("none", None);
    let (svg, err) = e.run(SRC, &[]);
    assert!(svg.contains(CLEAN) && !svg.contains(SKETCH));
    assert_eq!(err, "");
}

#[test]
fn config_sets_default() {
    let e = Env::new("sketch", Some("style: sketch\n"));
    let (svg, err) = e.run(SRC, &[]);
    assert!(svg.contains(SKETCH), "{}", err);
    assert_eq!(err, "");
}

#[test]
fn flag_beats_config() {
    let e = Env::new("flag", Some("style: sketch\n"));
    let (svg, _) = e.run(SRC, &["-s", "dark"]);
    assert!(svg.contains(DARK) && !svg.contains(SKETCH));
}

#[test]
fn source_style_beats_config() {
    let e = Env::new("source", Some("style: sketch\n"));
    let (svg, _) = e.run(&format!("style dark; {}", SRC), &[]);
    assert!(svg.contains(DARK) && !svg.contains(SKETCH));
}

#[test]
fn bad_style_warns_and_uses_clean() {
    let e = Env::new("bad", Some("style: nope\n"));
    let (svg, err) = e.run(SRC, &[]);
    assert!(svg.contains(CLEAN) && !svg.contains(SKETCH));
    assert_eq!(err.lines().count(), 1, "{}", err);
    assert!(err.contains("config.yaml") && err.contains("nope") && err.contains("sketch"), "{}", err);
}

#[test]
fn list_in_config_warns_and_uses_clean() {
    let e = Env::new("list", Some("style: all\n"));
    let (svg, err) = e.run(SRC, &[]);
    assert!(svg.contains(CLEAN));
    assert_eq!(err.lines().count(), 1, "{}", err);
}

#[test]
fn unsupported_line_warns_with_line_number_and_is_ignored() {
    let e = Env::new("lines", Some("style: sketch\nother: 1\n"));
    let (svg, err) = e.run(SRC, &[]);
    assert!(svg.contains(SKETCH));
    assert!(err.contains("config.yaml:2"), "{}", err);
}

#[test]
fn no_config_flag_ignores_file() {
    let e = Env::new("noflag", Some("style: sketch\n"));
    let (svg, err) = e.run(SRC, &["--no-config"]);
    assert!(svg.contains(CLEAN) && !svg.contains(SKETCH));
    assert_eq!(err, "");
}

#[test]
fn help_mentions_config() {
    let o = Command::new(env!("CARGO_BIN_EXE_wf")).arg("--help").output().unwrap();
    let t = String::from_utf8_lossy(&o.stdout);
    assert!(t.contains("--no-config") && t.contains("config.yaml"));
}
