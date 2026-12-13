//! User config file: `<config dir>/instant-wireframe/config.yaml`.
//!
//! Only a flat YAML subset is read: `key: value` lines, `#` comments, blank
//! lines, an optional leading `---`, optional quotes around the value. The one
//! known key is `style`.

use std::path::PathBuf;

/// Parsed config. `style` is the raw value, not yet checked against the styles.
#[derive(Debug, Default, PartialEq)]
pub struct Config {
    pub style: Option<String>,
}

/// Parses the file text. Returns the config and one `(line, message)` per
/// ignored line (1-based line numbers).
pub fn parse(text: &str) -> (Config, Vec<(usize, String)>) {
    let mut cfg = Config::default();
    let mut warns = Vec::new();
    let mut seen_content = false;
    for (idx, raw) in text.lines().enumerate() {
        let n = idx + 1;
        let raw = if n == 1 { raw.trim_start_matches('\u{feff}') } else { raw };
        let line = raw.trim_end();
        let t = line.trim_start();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let first = !seen_content;
        seen_content = true;
        if t == "---" && first {
            continue;
        }
        if t.len() != line.len() {
            warns.push((n, "nested or indented content is not supported".to_string()));
            continue;
        }
        if t.starts_with('-') && (t == "-" || t.starts_with("- ")) {
            warns.push((n, "lists are not supported".to_string()));
            continue;
        }
        let Some((key, rest)) = t.split_once(':') else {
            warns.push((n, "expected \"key: value\"".to_string()));
            continue;
        };
        let key = key.trim();
        if key.is_empty() || key.contains(char::is_whitespace) {
            warns.push((n, "expected \"key: value\"".to_string()));
            continue;
        }
        let value = match scalar(rest) {
            Ok(v) => v,
            Err(m) => {
                warns.push((n, m.to_string()));
                continue;
            }
        };
        match key {
            "style" => cfg.style = Some(value),
            _ => warns.push((n, format!("unknown key \"{}\"", key))),
        }
    }
    (cfg, warns)
}

/// The value part after `key:`: bare or quoted, trailing `# comment` allowed.
fn scalar(rest: &str) -> Result<String, &'static str> {
    let v = rest.trim();
    if v.is_empty() || v.starts_with('#') {
        return Err("empty value (nesting is not supported)");
    }
    let quote = v.chars().next().unwrap();
    if quote == '"' || quote == '\'' {
        let Some(end) = v[1..].find(quote) else { return Err("unclosed quote") };
        let after = v[end + 2..].trim();
        if !after.is_empty() && !after.starts_with('#') {
            return Err("unexpected text after the quoted value");
        }
        let inner = &v[1..end + 1];
        if inner.is_empty() {
            return Err("empty value");
        }
        return Ok(inner.to_string());
    }
    if v.starts_with(['[', '{', '|', '>', '&', '*', '!']) {
        return Err("only plain values are supported");
    }
    let bare = match v.find(" #") {
        Some(p) => v[..p].trim_end(),
        None => v,
    };
    Ok(bare.to_string())
}

/// Config file path from the environment. Pure so it can be tested.
pub fn path_from(get: &dyn Fn(&str) -> Option<String>, windows: bool) -> Option<PathBuf> {
    let non_empty = |k: &str| get(k).filter(|v| !v.is_empty());
    let base = if windows {
        PathBuf::from(non_empty("APPDATA")?)
    } else if let Some(x) = non_empty("XDG_CONFIG_HOME") {
        PathBuf::from(x)
    } else {
        PathBuf::from(non_empty("HOME")?).join(".config")
    };
    Some(base.join("instant-wireframe").join("config.yaml"))
}

/// Checks a config style value. `Err` carries the warning text.
pub fn validate(style: &str, valid: &[&str]) -> Result<(), String> {
    if valid.contains(&style) {
        return Ok(());
    }
    let why = if style == "all" || style.contains(',') {
        "lists and \"all\" are not allowed"
    } else {
        "unknown style"
    };
    Err(format!("{} \"{}\", using clean (valid: {})", why, style, valid.join(", ")))
}

/// Loads the default style from the config file. Missing file is silent;
/// every problem is one warning on stderr and never stops the run.
pub fn load_style(valid: &[&str]) -> Option<String> {
    let env = |k: &str| std::env::var(k).ok();
    let path = path_from(&env, cfg!(windows))?;
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(e) => {
            eprintln!("warning: {}: {}, config ignored", path.display(), e);
            return None;
        }
    };
    let (cfg, warns) = parse(&text);
    for (n, m) in warns {
        eprintln!("warning: {}:{}: {}, ignored", path.display(), n, m);
    }
    let style = cfg.style?;
    match validate(&style, valid) {
        Ok(()) => Some(style),
        Err(m) => {
            eprintln!("warning: {}: {}", path.display(), m);
            None
        }
    }
}

/// Style to hand to the renderer. `-s` wins; a `style` statement in the source
/// wins over the config (so the config is dropped); else the config; else None
/// (the renderer then uses `clean`).
pub fn effective_style(flag: Option<&str>, source_has_style: bool, config: Option<&str>) -> Option<String> {
    match flag {
        Some(f) => Some(f.to_string()),
        None if source_has_style => None,
        None => config.map(String::from),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(t: &str) -> (Option<String>, Vec<usize>) {
        let (c, w) = parse(t);
        (c.style, w.iter().map(|x| x.0).collect())
    }

    #[test]
    fn plain_quoted_and_comments() {
        assert_eq!(style("style: sketch"), (Some("sketch".into()), vec![]));
        assert_eq!(style("style: \"dark\""), (Some("dark".into()), vec![]));
        assert_eq!(style("style: 'dark'  # c"), (Some("dark".into()), vec![]));
        assert_eq!(style("style: bold # c"), (Some("bold".into()), vec![]));
        assert_eq!(style("# c\n\n---\nstyle: spec\n"), (Some("spec".into()), vec![]));
        assert_eq!(style("\u{feff}style: spec"), (Some("spec".into()), vec![]));
    }

    #[test]
    fn empty_file_is_fine() {
        assert_eq!(style(""), (None, vec![]));
        assert_eq!(style("# only a comment\n"), (None, vec![]));
    }

    #[test]
    fn last_style_wins() {
        assert_eq!(style("style: a\nstyle: b").0, Some("b".into()));
    }

    #[test]
    fn unsupported_lines_warn_with_line_number() {
        assert_eq!(style("a: 1\nstyle: dark\n"), (Some("dark".into()), vec![1]));
        assert_eq!(style("style: dark\n  nested: 1"), (Some("dark".into()), vec![2]));
        assert_eq!(style("style:\n  x: y"), (None, vec![1, 2]));
        assert_eq!(style("- a\nstyle: dark"), (Some("dark".into()), vec![1]));
        assert_eq!(style("style: [a, b]").1, vec![1]);
        assert_eq!(style("just words").1, vec![1]);
        assert_eq!(style("style: \"dark").1, vec![1]);
        assert_eq!(style("style: \"dark\" x").1, vec![1]);
        assert_eq!(style("style: dark\n---\n").1, vec![2]);
    }

    #[test]
    fn path_rules() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |k: &str| pairs.iter().find(|p| p.0 == k).map(|p| p.1.to_string())
        };
        let p = |e: &dyn Fn(&str) -> Option<String>, win| path_from(e, win).map(|p| p.to_string_lossy().replace('\\', "/"));
        assert_eq!(p(&env(&[("XDG_CONFIG_HOME", "/x"), ("HOME", "/h")]), false), Some("/x/instant-wireframe/config.yaml".into()));
        assert_eq!(p(&env(&[("XDG_CONFIG_HOME", ""), ("HOME", "/h")]), false), Some("/h/.config/instant-wireframe/config.yaml".into()));
        assert_eq!(p(&env(&[("APPDATA", "/a"), ("HOME", "/h")]), true), Some("/a/instant-wireframe/config.yaml".into()));
        assert_eq!(p(&env(&[]), false), None);
    }

    #[test]
    fn validation() {
        let valid = ["clean", "sketch"];
        assert!(validate("sketch", &valid).is_ok());
        assert!(validate("nope", &valid).unwrap_err().contains("clean, sketch"));
        assert!(validate("all", &valid).is_err());
        assert!(validate("clean,sketch", &valid).is_err());
    }

    #[test]
    fn precedence() {
        assert_eq!(effective_style(Some("dark"), true, Some("sketch")), Some("dark".into()));
        assert_eq!(effective_style(Some("all"), false, Some("sketch")), Some("all".into()));
        assert_eq!(effective_style(None, true, Some("sketch")), None);
        assert_eq!(effective_style(None, false, Some("sketch")), Some("sketch".into()));
        assert_eq!(effective_style(None, false, None), None);
    }
}
