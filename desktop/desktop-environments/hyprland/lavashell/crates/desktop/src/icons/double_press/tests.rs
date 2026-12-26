// SPDX-License-Identifier: GPL-3.0-only
use super::*;

const WITHIN: Duration = Duration::from_millis(300);
const QUICK: Duration = Duration::from_millis(120);

#[test]
fn a_third_quick_press_starts_a_new_pair() {
    let (mut presses, game, start) = (DoublePress::default(), Path::new("game"), Instant::now());
    assert!(!presses.completes(game, start, WITHIN));
    assert!(presses.completes(game, start + QUICK, WITHIN));
    assert!(!presses.completes(game, start + QUICK * 2, WITHIN));
}

#[test]
fn presses_on_two_shortcuts_or_too_far_apart_are_no_pair() {
    let (mut presses, game, start) = (DoublePress::default(), Path::new("game"), Instant::now());
    assert!(!presses.completes(game, start, WITHIN));
    assert!(!presses.completes(Path::new("other"), start + QUICK, WITHIN));
    assert!(!presses.completes(game, start + QUICK * 2, WITHIN));
    assert!(!presses.completes(game, start + QUICK * 2 + WITHIN, WITHIN));
}
