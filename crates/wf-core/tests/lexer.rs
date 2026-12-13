use wf_core::{parse, render, statements, Opts};

fn svg(src: &str) -> String {
    render(src, &Opts::default()).svg
}

#[test]
fn statements_carry_line_numbers() {
    let s = statements("t 1 1 a; t 2 2 b\n\n  t 3 3 c\n");
    let lines: Vec<usize> = s.iter().map(|(l, _)| *l).collect();
    assert_eq!(lines, vec![1, 1, 3]);
    assert_eq!(s[2].1, "t 3 3 c");
}

#[test]
fn bom_is_stripped() {
    let d = parse("\u{feff}t 1 1 a");
    assert_eq!(d.items.len(), 1);
    assert!(d.warnings.is_empty());
}

#[test]
fn cr_and_crlf_are_line_ends() {
    let lines = |src: &str| statements(src).iter().map(|(l, _)| *l).collect::<Vec<_>>();
    assert_eq!(lines("t 1 1 a\rt 2 2 b\rt 3 3 c"), vec![1, 2, 3]);
    assert_eq!(lines("t 1 1 a\r\nt 2 2 b\r\nt 3 3 c"), vec![1, 2, 3]);
    assert_eq!(lines("t 1 1 a\r\n\r\n\nt 2 2 b"), vec![1, 4]);
    let d = parse("phone\r\nfoo\r\n");
    assert_eq!(d.warnings[0].line, 2);
}

#[test]
fn escapes_make_characters_plain_text() {
    let s = svg(r#"t 5 5 a \# b \; c \| d \* e \\ f"#);
    assert!(s.contains(">a # b ; c | d * e \\ f<"), "{s}");
    let d = parse(r#"t 5 5 "say \"hi\"""#);
    assert_eq!(d.items.len(), 1);
    assert!(d.warnings.is_empty(), "{:?}", d.warnings);
    assert!(svg(r#"t 5 5 "say \"hi\"""#).contains("say &quot;hi&quot;"));
}

#[test]
fn escaped_separators_do_not_split() {
    let d = parse(r"t 5 5 a\;b");
    assert_eq!(d.items.len(), 1);
    let d = parse(r#"t 5 5 "a \" ; b""#);
    assert_eq!(d.items.len(), 1);
}

#[test]
fn other_backslashes_are_drawn() {
    assert!(svg(r"t 5 5 C:\temp\new").contains("C:\\temp\\new"));
}

#[test]
fn escaped_pipe_and_star_in_parts() {
    // `\|` stays inside one part, `\*` is not an active mark
    let s = svg(r"seg 0 0 200 30 a\|b|\*c|*d");
    assert!(s.contains(">a|b<") && s.contains(">*c<") && s.contains(">d<"), "{s}");
    let s = svg(r"chk 0 0 100 20 \*star");
    assert!(s.contains(">*star<"));
}

#[test]
fn quote_ends_at_line_end_with_warning() {
    let d = parse("t 1 1 \"abc\nt 2 2 x");
    assert_eq!(d.items.len(), 2);
    assert_eq!(d.warnings.len(), 1);
    assert_eq!(d.warnings[0].line, 1);
    assert_eq!(d.warnings[0].msg, "unterminated quote, closed at end of line");
    // the semicolon after an unterminated quote is plain text in that line
    let d = parse("t 1 1 \"a; b\nt 2 2 x");
    assert_eq!(d.items.len(), 2);
}

#[test]
fn comment_rule() {
    let d = parse("t 1 1 Issue #42");
    assert_eq!(d.items[0].label, "Issue #42");
    let d = parse("t 1 1 #fff");
    assert_eq!(d.items[0].label, "#fff");
    let d = parse("# note");
    assert!(d.items.is_empty() && d.warnings.is_empty());
    let d = parse("   # note\nt 1 1 x # note");
    assert_eq!(d.items.len(), 1);
    assert_eq!(d.items[0].label, "x");
    let d = parse("t 1 1 x #");
    assert_eq!(d.items[0].label, "x");
    // a comment after `;` at the start of a statement
    let d = parse("t 1 1 x; #fff here\nt 2 2 y");
    assert_eq!(d.items.len(), 2);
    // `#` inside quotes is text
    let d = parse("t 1 1 \"a # b\"");
    assert_eq!(d.items[0].label, "a # b");
    // an escaped hash is never a comment
    let d = parse(r"t 1 1 a \# b");
    assert_eq!(d.items[0].label, r"a \# b");
}

#[test]
fn control_characters_are_removed_with_a_warning() {
    let d = parse("t 1 1 a\u{7}b\u{1}c");
    assert_eq!(d.items[0].label, "abc");
    assert_eq!(d.warnings.len(), 1);
    assert_eq!(d.warnings[0].msg, "removed 2 control character(s)");
    // tab is whitespace, not removed
    let d = parse("t\t1 1 a");
    assert_eq!(d.items.len(), 1);
    assert!(d.warnings.is_empty());
}
