// SPDX-License-Identifier: GPL-3.0-only
use hyprland_shell_auth::{CheckerUnusable, PasswordChecker};
use std::env;
use std::path::PathBuf;

const WALLPAPER: &str = "HYPRLAND_LOCKSCREEN_WALLPAPER";
const MAIN_MONITOR: &str = "HYPRLAND_LOCKSCREEN_MONITOR";
const PAM_SERVICE: &str = "HYPRLAND_LOCKSCREEN_PAM_SERVICE";
const USER: &str = "USER";

#[derive(Clone, Debug)]
pub struct MonitorDescription(pub String);

impl MonitorDescription {
    pub fn matches(&self, description: &str) -> bool {
        description.starts_with(&self.0)
    }
}

pub struct LockSettings {
    pub wallpaper: Option<PathBuf>,
    pub main_monitor: Option<MonitorDescription>,
    pub checker: Result<PasswordChecker, CheckerUnusable>,
}

impl LockSettings {
    pub fn from_environment() -> Self {
        let wallpaper = env::var_os(WALLPAPER).map(PathBuf::from);
        if wallpaper.is_none() {
            log::warn!("{WALLPAPER} is not set, so the lock screen shows no wallpaper");
        }
        let main_monitor = env::var(MAIN_MONITOR).ok().map(MonitorDescription);
        if main_monitor.is_none() {
            log::warn!("{MAIN_MONITOR} is not set, so every monitor shows the password field");
        }
        let service = env::var_os(PAM_SERVICE).unwrap_or_default();
        let user = env::var_os(USER).unwrap_or_default();
        Self {
            wallpaper,
            main_monitor,
            checker: PasswordChecker::new(service, user),
        }
    }
}
