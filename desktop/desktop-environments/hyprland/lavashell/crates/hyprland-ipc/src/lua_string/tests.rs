// SPDX-License-Identifier: GPL-3.0-only
use super::*;

#[test]
fn plain_text_is_only_enclosed_in_quotes() {
    assert_eq!(
        quoted("uwsm app -- spotify.desktop"),
        r#""uwsm app -- spotify.desktop""#
    );
}

#[test]
fn quotes_and_backslashes_are_escaped() {
    assert_eq!(
        quoted(r#"wofi -p "Search…" \n"#),
        r#""wofi -p \"Search…\" \\n""#
    );
}

#[test]
fn control_characters_become_decimal_escapes() {
    assert_eq!(quoted("a\nb\0"), r#""a\010b\000""#);
}
