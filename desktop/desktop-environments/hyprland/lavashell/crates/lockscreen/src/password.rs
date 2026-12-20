// SPDX-License-Identifier: GPL-3.0-only
use crate::sources::Reading;
use hyprland_shell_auth::{CheckerUnusable, PasswordChecker, Verdict};
use hyprland_unlock_scene::CheckOutcome;
use lavashell::errors::message_chain;
use lavashell::prelude::MessageSender;
use std::sync::mpsc::Receiver;
use zeroize::Zeroizing;

pub fn check_typed(
    checker: &Result<PasswordChecker, CheckerUnusable>,
    typed: &Receiver<Zeroizing<String>>,
    readings: &MessageSender<Reading>,
) {
    if let Err(unusable) = checker {
        log::error!("{}", message_chain(unusable));
    }
    for password in typed {
        let outcome = match checker {
            Ok(checker) => outcome(checker, &password),
            Err(_) => CheckOutcome::Uncheckable,
        };
        if readings.send(Reading::Checked(outcome)).is_err() {
            return;
        }
    }
}

fn outcome(checker: &PasswordChecker, password: &str) -> CheckOutcome {
    match checker.check(password) {
        Ok(Verdict::Accepted) => CheckOutcome::Accepted,
        Ok(Verdict::Rejected) => CheckOutcome::Rejected,
        Err(uncheckable) => {
            log::error!("{}", message_chain(uncheckable));
            CheckOutcome::Uncheckable
        }
    }
}
