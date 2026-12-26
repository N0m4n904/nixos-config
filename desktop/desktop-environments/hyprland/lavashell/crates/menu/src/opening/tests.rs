// SPDX-License-Identifier: GPL-3.0-only
use super::MenuOpening;
use lavashell::prelude::*;

const ULTRAWIDE: Dp = Dp::new(3440.0);

#[test]
fn a_click_in_the_second_half_opens_the_menu_toward_the_start() {
    assert_eq!(
        MenuOpening::toward_room(Dp::new(3270.0), ULTRAWIDE),
        MenuOpening::TowardStart {
            from_end: Dp::new(170.0)
        }
    );
}

#[test]
fn a_click_in_the_first_half_opens_the_menu_toward_the_end() {
    assert_eq!(
        MenuOpening::toward_room(Dp::new(400.0), ULTRAWIDE),
        MenuOpening::TowardEnd {
            from_start: Dp::new(400.0)
        }
    );
}
