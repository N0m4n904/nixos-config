// SPDX-License-Identifier: GPL-3.0-only
use super::MenuOpening;
use lavashell::prelude::*;

const ULTRAWIDE: Dp = Dp::new(3440.0);

#[test]
fn a_click_in_the_right_half_opens_the_menu_leftward_from_the_click() {
    assert_eq!(
        MenuOpening::toward_room(Dp::new(3270.0), ULTRAWIDE),
        MenuOpening::Leftward {
            right: Dp::new(170.0)
        }
    );
}

#[test]
fn a_click_in_the_left_half_opens_the_menu_rightward_from_the_click() {
    assert_eq!(
        MenuOpening::toward_room(Dp::new(400.0), ULTRAWIDE),
        MenuOpening::Rightward {
            left: Dp::new(400.0)
        }
    );
}
