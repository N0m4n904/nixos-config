// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
#[cfg(feature = "greetd")]
mod greetd;
#[cfg(feature = "pam")]
mod pam;

#[cfg(feature = "greetd")]
pub use greetd::{GreetdLogin, LoginUnfinished};
#[cfg(feature = "pam")]
pub use pam::{CheckerUnusable, PasswordChecker, PasswordUncheckable};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Accepted,
    Rejected,
}
