// SPDX-License-Identifier: GPL-3.0-only
use super::{CheckerUnusable, PasswordChecker, Verdict, verdict};
use nonstick::ErrorCode;
use std::ffi::OsString;

#[test]
fn a_wrong_password_or_unknown_user_is_rejected_and_other_failures_are_no_verdict() {
    assert_eq!(verdict(Ok(())), Ok(Verdict::Accepted));
    for refusal in [
        ErrorCode::AuthenticationError,
        ErrorCode::CredentialsInsufficient,
        ErrorCode::UserUnknown,
        ErrorCode::MaxTries,
    ] {
        assert_eq!(verdict(Err(refusal)), Ok(Verdict::Rejected), "{refusal:?}");
    }
    for failure in [
        ErrorCode::ServiceError,
        ErrorCode::SystemError,
        ErrorCode::Abort,
    ] {
        assert_eq!(verdict(Err(failure)), Err(failure), "{failure:?}");
    }
}

#[test]
fn names_with_a_nul_byte_make_no_checker() {
    let service = PasswordChecker::new(OsString::from("lock\0screen"), OsString::from("noah"));
    assert!(matches!(service, Err(CheckerUnusable::ServiceName(_))));
    let user = PasswordChecker::new(OsString::from("lockscreen"), OsString::from("no\0ah"));
    assert!(matches!(user, Err(CheckerUnusable::UserName(_))));
}
