// SPDX-License-Identifier: GPL-3.0-only
use super::{ChannelLevel, Movement};

#[test]
fn a_fader_next_to_its_rest_was_not_moved() {
    let mut level = ChannelLevel::new(196);
    assert_eq!(level.observe(195), Movement::AtRest);
    assert_eq!(level.shown(), 196);
}

#[test]
fn a_fader_pushed_away_was_moved_by_hand() {
    let mut level = ChannelLevel::new(196);
    assert_eq!(level.observe(150), Movement::ByHand);
    assert_eq!(level.shown(), 150);
}

#[test]
fn a_slow_push_adds_up_to_a_movement() {
    let mut level = ChannelLevel::new(100);
    let movements = [103, 105, 107].map(|volume| level.observe(volume));
    assert_eq!(
        movements,
        [Movement::AtRest, Movement::AtRest, Movement::ByHand]
    );
}

#[test]
fn the_last_bit_of_a_push_is_shown() {
    let mut level = ChannelLevel::new(100);
    assert_eq!(level.observe(150), Movement::ByHand);
    assert_eq!(level.observe(152), Movement::AtRest);
    assert_eq!(level.shown(), 152);
}

#[test]
fn volumes_the_shell_set_are_no_movement() {
    let mut level = ChannelLevel::new(196);
    level.set(181);
    level.set(168);
    assert_eq!(level.observe(181), Movement::AtRest);
    assert_eq!(level.shown(), 168);
    assert_eq!(level.observe(168), Movement::AtRest);
    assert_eq!(level.shown(), 168);
}

#[test]
fn a_volume_that_was_never_sent_does_not_hold_back_the_newer_one() {
    let mut level = ChannelLevel::new(196);
    level.set(181);
    level.set(168);
    assert_eq!(level.observe(168), Movement::AtRest);
    assert_eq!(level.observe(120), Movement::ByHand);
    assert_eq!(level.shown(), 120);
}

#[test]
fn the_motor_settling_next_to_the_set_volume_changes_nothing() {
    let mut level = ChannelLevel::new(196);
    level.set(181);
    let movements = [181, 185, 182].map(|volume| level.observe(volume));
    assert_eq!(movements, [Movement::AtRest; 3]);
    assert_eq!(level.shown(), 181);
}

#[test]
fn an_unchanged_volume_is_no_movement_while_a_newer_one_is_on_its_way() {
    let mut level = ChannelLevel::new(196);
    level.set(100);
    assert_eq!(level.observe(196), Movement::AtRest);
    assert_eq!(level.shown(), 100);
}
