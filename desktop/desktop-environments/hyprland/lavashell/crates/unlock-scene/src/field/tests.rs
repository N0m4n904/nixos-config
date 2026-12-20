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
