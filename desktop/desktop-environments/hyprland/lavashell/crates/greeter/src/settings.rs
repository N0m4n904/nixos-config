// SPDX-License-Identifier: GPL-3.0-only
use hyprland_shell_auth::GreetdLogin;
use hyprland_unlock_screens::ScreenSettings;
use std::env::{self, VarError};
use std::path::PathBuf;

// https://man.sr.ht/~kennylevinsen/greetd/ (greetd-ipc(7), checked 2026-12-20): greetd tells its
// greeter where to reach it in this variable.
const GREETD_SOCKET: &str = "GREETD_SOCK";
const USER: &str = "HYPRLAND_GREETER_USER";
const DISPLAY_NAME: &str = "HYPRLAND_GREETER_DISPLAY_NAME";
const SESSION: &str = "HYPRLAND_GREETER_SESSION";

#[derive(Debug, thiserror::Error)]
#[error("{name} cannot be read")]
pub struct SettingUnreadable {
    name: &'static str,
    #[source]
    cause: VarError,
}

pub struct GreeterSettings {
    pub display_name: String,
    pub login: GreetdLogin,
    pub screens: ScreenSettings,
}

impl GreeterSettings {
    pub fn from_environment() -> Result<Self, SettingUnreadable> {
        let socket = PathBuf::from(required(GREETD_SOCKET)?);
        let login = GreetdLogin::new(socket, required(USER)?, required(SESSION)?);
        Ok(Self {
            display_name: required(DISPLAY_NAME)?,
            login,
            screens: ScreenSettings::from_environment(),
        })
    }
}

fn required(name: &'static str) -> Result<String, SettingUnreadable> {
    env::var(name).map_err(|cause| SettingUnreadable { name, cause })
}
