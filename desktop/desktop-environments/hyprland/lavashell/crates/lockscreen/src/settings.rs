// SPDX-License-Identifier: GPL-3.0-only
use hyprland_shell_auth::{CheckerUnusable, PasswordChecker};
use hyprland_unlock_screens::ScreenSettings;
use std::env;

const PAM_SERVICE: &str = "HYPRLAND_LOCKSCREEN_PAM_SERVICE";
const USER: &str = "USER";

pub struct LockSettings {
    pub screens: ScreenSettings,
    pub checker: Result<PasswordChecker, CheckerUnusable>,
}

impl LockSettings {
    pub fn from_environment() -> Self {
        let service = env::var_os(PAM_SERVICE).unwrap_or_default();
        let user = env::var_os(USER).unwrap_or_default();
        Self {
            screens: ScreenSettings::from_environment(),
            checker: PasswordChecker::new(service, user),
        }
    }
}
