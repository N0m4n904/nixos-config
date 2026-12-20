// SPDX-License-Identifier: GPL-3.0-only
use super::*;

const REJECTED: CheckState = CheckState::Finished(CheckOutcome::Rejected);
const UNCHECKABLE: CheckState = CheckState::Finished(CheckOutcome::Uncheckable);

#[test]
fn a_rejection_names_caps_lock_when_it_is_on() {
    assert_eq!(message(REJECTED, false), Message::Rejected);
    assert_eq!(message(REJECTED, true), Message::RejectedWithCapsLock);
}

#[test]
fn caps_lock_is_shown_while_typing_and_an_unchecked_password_says_so() {
    assert_eq!(message(CheckState::Waiting, true), Message::CapsLock);
    assert_eq!(message(CheckState::Waiting, false), Message::None);
    assert_eq!(message(UNCHECKABLE, true), Message::Uncheckable);
}

#[test]
fn the_field_shows_it_takes_typing_until_a_check_starts() {
    assert_eq!(rim(CheckState::Waiting, true), Rim::Ready);
    assert_eq!(rim(UNCHECKABLE, true), Rim::Ready);
    assert_eq!(rim(CheckState::Checking, false), Rim::Plain);
    assert_eq!(rim(REJECTED, true), Rim::Rejected);
}
