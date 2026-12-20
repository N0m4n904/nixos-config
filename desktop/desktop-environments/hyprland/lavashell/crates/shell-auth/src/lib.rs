// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
use nonstick::{AuthnFlags, ConversationAdapter, ErrorCode, Transaction, TransactionBuilder};
use std::cell::Cell;
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Accepted,
    Rejected,
}

#[derive(Debug, thiserror::Error)]
pub enum CheckerUnusable {
    #[error("the PAM service name {0:?} holds a NUL byte")]
    ServiceName(OsString),
    #[error("the user name {0:?} holds a NUL byte")]
    UserName(OsString),
}

#[derive(Debug, thiserror::Error)]
#[error("PAM could not check the password of {user:?} with the service {service:?}")]
pub struct PasswordUncheckable {
    service: OsString,
    user: OsString,
    #[source]
    cause: ErrorCode,
}

pub struct PasswordChecker {
    service: OsString,
    user: OsString,
}

impl PasswordChecker {
    pub fn new(service: OsString, user: OsString) -> Result<Self, CheckerUnusable> {
        let holds_nul = |name: &OsStr| name.as_bytes().contains(&0);
        if holds_nul(&service) {
            return Err(CheckerUnusable::ServiceName(service));
        }
        if holds_nul(&user) {
            return Err(CheckerUnusable::UserName(user));
        }
        Ok(Self { service, user })
    }

    pub fn check(&self, password: &str) -> Result<Verdict, PasswordUncheckable> {
        let answer = PasswordAnswer {
            password,
            answered: Cell::new(false),
        };
        let authenticated = TransactionBuilder::new_with_service(&self.service)
            .username(&self.user)
            .build(answer.into_conversation())
            .and_then(|mut transaction| {
                transaction.authenticate(AuthnFlags::SILENT | AuthnFlags::DISALLOW_NULL_AUTHTOK)
            });
        verdict(authenticated).map_err(|cause| PasswordUncheckable {
            service: self.service.clone(),
            user: self.user.clone(),
            cause,
        })
    }
}

fn verdict(authenticated: nonstick::Result<()>) -> Result<Verdict, ErrorCode> {
    match authenticated {
        Ok(()) => Ok(Verdict::Accepted),
        Err(
            ErrorCode::AuthenticationError
            | ErrorCode::CredentialsInsufficient
            | ErrorCode::UserUnknown
            | ErrorCode::MaxTries,
        ) => Ok(Verdict::Rejected),
        Err(cause) => Err(cause),
    }
}

struct PasswordAnswer<'a> {
    password: &'a str,
    answered: Cell<bool>,
}

impl ConversationAdapter for PasswordAnswer<'_> {
    fn prompt(
        &self,
        _visible_prompt_is_never_answered: impl AsRef<OsStr>,
    ) -> nonstick::Result<OsString> {
        Err(ErrorCode::ConversationError)
    }

    fn masked_prompt(&self, _prompt: impl AsRef<OsStr>) -> nonstick::Result<OsString> {
        if self.answered.replace(true) {
            return Err(ErrorCode::ConversationError);
        }
        Ok(self.password.into())
    }

    fn error_msg(&self, message: impl AsRef<OsStr>) {
        log::info!("PAM reports: {}", message.as_ref().display());
    }

    fn info_msg(&self, message: impl AsRef<OsStr>) {
        log::info!("PAM says: {}", message.as_ref().display());
    }
}

#[cfg(test)]
mod tests;
