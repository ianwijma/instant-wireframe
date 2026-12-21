//! Diagnostics (decision 41): rustc-style problems with a place, a caret label and a help.

use wf_core::diagnostic::{closest, did_you_mean};
use wf_core::{diagnostics, format_all, parse, parse_with, Diagnostic, Resolve, Warning};

fn diags(src: &str) -> Vec<Diagnostic> {
    let d = parse(src);
    diagnostics(&d.warnings, &d.sources, &d.order)
}

fn one(src: &str) -> Diagnostic {
    let v = diags(src);
    assert_eq!(v.len(), 1, "{:?}", v);
    v.into_iter().next().unwrap()
}

#[test]
fn exact_text_with_help() {
    let d = one("phone\n\n  buton \"Sign in\"");
    let want = "warning: unknown command \"buton\"\n --> <input>:3:3\n  |\n3 |   buton \"Sign in\"\n  |   ^^^^^ not a known element\n  |\n  = help: did you mean `button`?\n";
    assert_eq!(d.format(false), want);
    assert_eq!((d.line, d.column, d.end_column), (3, 3, 8));
    assert_eq!(d.source_line, "  buton \"Sign in\"");
    assert_eq!(d.severity, "warning");
    assert_eq!(d.help.as_deref(), Some("did you mean `button`?"));
}

#[test]
fn no_help_omits_the_last_two_lines() {
    let d = Diagnostic {
        severity: "warning",
        kind: "warning",
        message: "m".into(),
        file: Some("a.wf".into()),
        line: 4,
        column: 1,
        end_column: 4,
        source_line: "abc".into(),
        label: "here".into(),
        help: None,
    };
    assert_eq!(d.format(false), "warning: m\n --> a.wf:4:1\n  |\n4 | abc\n  | ^^^ here\n");
}

#[test]
fn gutter_is_as_wide_as_the_line_number() {
    let d = Diagnostic {
        severity: "warning",
        kind: "warning",
        message: "m".into(),
        file: None,
        line: 12,
        column: 2,
        end_column: 3,
        source_line: "xy".into(),
        label: "l".into(),
        help: Some("h".into()),
    };
    assert_eq!(d.format(false), "warning: m\n  --> <input>:12:2\n   |\n12 | xy\n   |  ^ l\n   |\n   = help: h\n");
}

#[test]
fn column_after_a_semicolon_on_the_same_line() {
    let d = one("t 1 1 a; buton x");
    assert_eq!((d.line, d.column, d.end_column), (1, 10, 15));
    assert_eq!(d.source_line, "t 1 1 a; buton x");
    assert!(d.format(false).contains(&format!("  | {}^^^^^ not a known element\n", " ".repeat(9))));
}

#[test]
fn columns_count_chars_and_carets_pad_by_width() {
    // two wide characters before the span: 10 chars, 12 columns of display width
    let d = one("t 1 1 日本; buton");
    assert_eq!((d.column, d.end_column), (11, 16));
    assert!(d.format(false).contains(&format!("  | {}^^^^^ not a known element\n", " ".repeat(12))), "{}", d.format(false));
    // an emoji is wide too; a combining mark takes no room
    let d = one("t 1 1 😀; buton");
    assert_eq!((d.column, d.end_column), (10, 15));
    assert!(d.format(false).contains(&format!("  | {}^^^^^ not", " ".repeat(10))));
    let d = one("t 1 1 e\u{301}; buton");
    assert_eq!(d.column, 11);
    assert!(d.format(false).contains(&format!("  | {}^^^^^ not", " ".repeat(9))));
}

#[test]
fn a_wide_span_gets_wide_carets() {
    let w = Warning::new(1, "t 1 1 日本", "m").span("日本");
    let d = &diagnostics(&[w], &[(None, "t 1 1 日本".to_string())], &[])[0];
    assert_eq!((d.column, d.end_column), (7, 9));
    assert!(d.format(false).contains("^^^^ "), "{}", d.format(false));
}

#[test]
fn tabs_are_kept_in_the_padding() {
    let d = one("\tbuton x");
    assert_eq!(d.column, 2);
    assert!(d.format(false).contains("  | \t^^^^^ not a known element\n"), "{:?}", d.format(false));
}

struct One;

impl Resolve for One {
    fn read(&self, path: &str, _from: Option<&str>) -> Result<(String, String), String> {
        Ok((path.to_string(), "t 1 1 a\n  buton x".to_string()))
    }
}

#[test]
fn included_file_names_itself_and_shows_its_own_line() {
    let d = parse_with("phone\nuse p.wf", None, &One);
    let v = diagnostics(&d.warnings, &d.sources, &d.order);
    assert_eq!(v.len(), 1, "{:?}", v);
    assert_eq!(v[0].file.as_deref(), Some("p.wf"));
    assert_eq!((v[0].line, v[0].column), (2, 3));
    assert_eq!(v[0].source_line, "  buton x");
    let t = v[0].format(false);
    assert!(t.contains(" --> p.wf:2:3\n"), "{}", t);
    assert!(t.contains("2 |   buton x\n"), "{}", t);
    // the top file and the included file are both kept
    assert_eq!(d.sources.len(), 2);
    assert_eq!(d.sources[0].0, None);
}

#[test]
fn a_warning_without_a_line_has_no_position() {
    let w = Warning::new(0, "", "boom");
    let d = &diagnostics(&[w.clone()], &[], &[])[0];
    assert_eq!((d.line, d.column, d.end_column), (0, 0, 0));
    assert_eq!(d.format(false), "warning: boom\n");
    let d = &diagnostics(&[w.help("fix it")], &[], &[])[0];
    assert_eq!(d.format(false), "warning: boom\n  = help: fix it\n");
}

#[test]
fn a_missing_source_falls_back_to_the_statement() {
    let w = Warning::new(3, "buton x", "m");
    let d = &diagnostics(&[w], &[], &[])[0];
    assert_eq!((d.column, d.end_column), (1, 8));
    assert_eq!(d.source_line, "buton x");
    assert_eq!(d.label, "here");
}

#[test]
fn colour_off_has_no_escapes_and_on_paints() {
    let d = one("buton x");
    assert!(!d.format(false).contains('\x1b'));
    let c = d.format(true);
    assert!(c.contains("\x1b[1;33mwarning\x1b[0m"), "{:?}", c);
    assert!(c.contains("\x1b[1;34m-->\x1b[0m"), "{:?}", c);
    assert!(c.contains("\x1b[1m"), "{:?}", c);
    assert!(!format_all(&[d], false).contains('\x1b'));
}

#[test]
fn format_all_puts_a_blank_line_between() {
    let v = diags("buton x\nfoo y");
    assert_eq!(v.len(), 2);
    let t = format_all(&v, false);
    assert!(t.contains("\n\nwarning: unknown command \"foo\""), "{}", t);
    assert!(t.ends_with('\n') && !t.ends_with("\n\n"));
}

#[test]
fn json_has_every_field_and_null_for_none() {
    let d = one("foo y");
    let j = d.json();
    assert!(j.starts_with("{\"severity\":\"warning\",\"kind\":\"warning\",\"message\":\"unknown command \\\"foo\\\"\",\"file\":null,\"line\":1,\"column\":1,\"end_column\":4,"), "{}", j);
    assert!(j.contains("\"source_line\":\"foo y\""), "{}", j);
    assert!(j.contains("\"label\":\"not a known element\""), "{}", j);
    assert!(j.ends_with("\"help\":null}") || j.contains("\"help\":\""), "{}", j);
}

#[test]
fn flags_and_numbers_are_underlined() {
    let d = one("btn 10 10 100 40 Go .bluee");
    assert_eq!(d.label, "unknown flag");
    assert_eq!((d.column, d.end_column), (21, 27));
    assert_eq!(d.help.as_deref(), Some("did you mean `.blue`?"));
    let d = one("slider 10 10 100 40 .p500");
    assert_eq!(d.label, "clamped to 100");
    assert_eq!((d.column, d.end_column), (21, 26));
    assert_eq!(d.help.as_deref(), Some("the allowed range is 0..100"));
}

#[test]
fn control_characters_never_reach_the_source_line() {
    let w = Warning::new(1, "buton x", "m");
    let d = &diagnostics(&[w], &[(None, "bu\x1b[31mton x\t".to_string())], &[])[0];
    assert!(!d.source_line.contains('\x1b'), "{:?}", d.source_line);
    assert_eq!(d.source_line, "bu[31mton x\t");
    // the lexer drops them too, so a statement with one still matches
    let all = diags("buton\x1b x");
    assert_eq!(all.len(), 2);
    let d = all.last().unwrap();
    assert!(!format_all(&all, false).contains('\x1b'));
    assert_eq!((d.column, d.end_column), (1, 6));
}

#[test]
fn a_cut_statement_is_underlined_to_its_end() {
    // 100-char statement: Warning::new keeps 77 chars + "..."
    let long = format!("buton {}", "x".repeat(94));
    let src = format!("t 1 1 a; {}; t 2 2 b", long);
    let w = Warning::new(1, &long, "m");
    assert!(w.stmt.ends_with("..."));
    let d = &diagnostics(&[w], &[(None, src)], &[])[0];
    assert_eq!(d.column, 10);
    assert_eq!(d.end_column, 10 + 100);
    // the exact 80-char statement that really ends in `...` is not shortened
    let exact = format!("buton {}...", "x".repeat(71));
    assert_eq!(exact.chars().count(), 80);
    let w = Warning::new(1, &exact, "m");
    let d = &diagnostics(&[w], &[(None, format!("{}; t 2 2 b", exact))], &[])[0];
    assert_eq!((d.column, d.end_column), (1, 81));
}

#[test]
fn the_same_statement_twice_on_a_line_gets_its_own_column() {
    let v = diags("foo; foo");
    assert_eq!(v.len(), 2);
    assert_eq!((v[0].column, v[0].end_column), (1, 4));
    assert_eq!((v[1].column, v[1].end_column), (6, 9));
    let v = diags("btn 1 1 9 9 foo; foo");
    // the btn's label is `foo`: only the second statement warns
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].column, 18);
}

#[test]
fn empty_segments_are_not_statements() {
    let v = diags("foo;;foo;foo");
    assert_eq!(v.len(), 3);
    assert_eq!((v[0].column, v[1].column, v[2].column), (1, 6, 10));
    let v = diags("foo;; foo");
    assert_eq!(v.len(), 2);
    assert_eq!(v[1].column, 7);
}

struct P;

impl Resolve for P {
    fn read(&self, path: &str, _from: Option<&str>) -> Result<(String, String), String> {
        Ok((path.to_string(), "t 1 1 a\nt 2 2 b".to_string()))
    }
}

#[test]
fn a_use_between_two_statements_of_a_line_is_stepped_over() {
    let d = parse_with("foo; use p.wf; foo", None, &P);
    let v = diagnostics(&d.warnings, &d.sources, &d.order);
    assert_eq!(v.len(), 2, "{:?}", v);
    assert_eq!((v[0].column, v[1].column), (1, 16));
}

fn report(src: &str) -> wf_core::Report {
    wf_core::check(&parse(src), "", None)
}

#[test]
fn an_overlap_finding_is_a_block_on_the_later_statement() {
    let r = report("b 10 10 100 100 A\nb 50 50 150 150 B");
    let v: Vec<_> = r.diagnostics().into_iter().filter(|d| d.kind == "overlap").collect();
    assert_eq!(v.len(), 1, "{}", r.human());
    let d = &v[0];
    assert_eq!((d.severity, d.line, d.column), ("warning", 2, 1));
    assert_eq!(d.end_column, 1 + "b 50 50 150 150 B".chars().count());
    assert_eq!(d.label, "overlaps `b` at line 1");
    assert_eq!(d.help.as_deref(), Some("move or resize one of them"));
    let t = d.format(false);
    assert!(t.starts_with("overlap: b \"B\" overlaps b \"A\"\n"), "{}", t);
    assert!(t.contains("2 | b 50 50 150 150 B\n"), "{}", t);
    assert!(t.contains("^ overlaps `b` at line 1"), "{}", t);
    // the text report has the block, the old one-line form is gone
    assert!(r.human().contains(&t), "{}", r.human());
    assert!(!r.human().contains("line 2 overlap:"), "{}", r.human());
}

#[test]
fn json_carries_the_kind_for_warnings_and_findings() {
    let r = report("b 10 10 100 100 A\nb 50 50 150 150 B\nfoo y");
    let j = r.json();
    assert!(j.contains("\"kind\":\"warning\",\"severity\":\"warning\""), "{}", j);
    let f = j.split("\"findings\":[").nth(1).unwrap();
    assert!(f.contains("\"kind\":\"overlap\""), "{}", f);
    for key in ["\"column\":1", "\"end_column\":", "\"source_line\":\"b 50 50 150 150 B\"", "\"label\":\"overlaps `b` at line 1\"", "\"help\":\"move or resize one of them\"", "\"severity\":\"warning\""] {
        assert!(f.contains(key), "{} in {}", key, f);
    }
    assert_eq!(r.diagnostics().last().unwrap().kind, "overlap");
    assert!(r.diagnostics()[0].json().contains("\"kind\":\"warning\""));
}

#[test]
fn did_you_mean_suggests_close_names_only() {
    let names = ["button", "box", "text"];
    assert_eq!(closest("buton", names), Some("button"));
    assert_eq!(did_you_mean("tex", names).as_deref(), Some("did you mean `text`?"));
    assert_eq!(closest("zzzzz", names), None);
    assert_eq!(closest("x", names), None);
}
