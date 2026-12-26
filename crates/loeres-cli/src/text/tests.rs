use super::*;

#[test]
fn hazards_are_escaped_and_text_is_kept() {
    assert_eq!(
        escaped("a\nb\r\tc\u{1b}\u{9b}\u{202e}\u{2028}é 😀 \\"),
        "a\\nb\\r\\tc\\u{1b}\\u{9b}\\u{202e}\\u{2028}é 😀 \\"
    );
}

#[test]
fn a_cut_counts_printed_characters_and_keeps_an_escape_whole() {
    assert_eq!(clipped("abcdef", 6), "abcdef");
    assert_eq!(clipped("abcdefg", 6), "abcdef…");
    assert_eq!(clipped("abcde\u{1b}", 6), "abcde…");
    assert_eq!(clipped("é", 1), "é");
    assert_eq!(clipped("ab", 0), "…");
}

#[test]
fn a_quoted_message_indents_every_line_after_the_first() {
    assert_eq!(quoted("one\ntwo\r\nthree\n"), "one\n  two\n  three");
}

#[test]
fn a_quoted_message_is_at_most_twelve_lines() {
    let twelve = ["x"; LINES_LIMIT].join("\n");
    assert_eq!(quoted(&twelve), ["x"; LINES_LIMIT].join("\n  "));
    let thirteen = ["x"; LINES_LIMIT + 1].join("\n");
    let shown = quoted(&thirteen);
    assert_eq!(shown.lines().count(), LINES_LIMIT);
    assert_eq!(shown.lines().last(), Some("  …"));
}

#[test]
fn a_quoted_message_has_a_bound_in_bytes() {
    let wide = [&"😀".repeat(LINE_LIMIT)[..]; LINES_LIMIT].join("\n");
    let shown = quoted(&wide);
    assert!(shown.len() <= BYTES_LIMIT + 8, "{} bytes", shown.len());
    assert_eq!(shown.lines().last(), Some("  …"));
}
