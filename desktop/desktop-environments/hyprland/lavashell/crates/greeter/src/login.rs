// SPDX-License-Identifier: GPL-3.0-only
use crate::sources::Reading;
use hyprland_shell_auth::{GreetdLogin, Verdict};
use hyprland_unlock_scene::CheckOutcome;
use lavashell::errors::message_chain;
use lavashell::prelude::MessageSender;
use std::sync::mpsc::Receiver;
use zeroize::Zeroizing;

pub fn log_in_with_typed(
    login: &GreetdLogin,
    typed: &Receiver<Zeroizing<String>>,
    readings: &MessageSender<Reading>,
) {
    for password in typed {
        let outcome = match login.log_in(&password) {
            Ok(Verdict::Accepted) => CheckOutcome::Accepted,
            Ok(Verdict::Rejected) => CheckOutcome::Rejected,
            Err(unfinished) => {
                log::error!("{}", message_chain(unfinished));
                CheckOutcome::Uncheckable
            }
        };
        if readings.send(Reading::Checked(outcome)).is_err() {
            return;
        }
    }
}
