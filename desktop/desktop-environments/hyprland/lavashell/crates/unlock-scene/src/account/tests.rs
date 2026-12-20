// SPDX-License-Identifier: GPL-3.0-only
use super::*;

#[test]
fn the_avatar_shows_the_first_letter_of_the_name_in_capitals() {
    assert_eq!(initial_of("noah"), "N");
    assert_eq!(initial_of("ßen"), "SS");
    assert_eq!(initial_of(""), "");
}
