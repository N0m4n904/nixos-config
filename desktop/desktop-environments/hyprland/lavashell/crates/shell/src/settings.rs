// SPDX-License-Identifier: GPL-3.0-only
use std::env::{self, VarError};
use std::path::PathBuf;

const BAR_MONITOR: &str = "HYPRLAND_SHELL_BAR_MONITOR";
const CLIPBOARD_HISTORY: &str = "HYPRLAND_SHELL_CLIPBOARD_HISTORY";
const PANEL_SOCKET: &str = "HYPRLAND_SHELL_PANEL_SOCKET";

pub struct Settings {
    pub bar_monitor: MonitorDescription,
    pub clipboard_history: PathBuf,
    pub panel_socket: PathBuf,
}

#[derive(Clone, Debug)]
pub struct MonitorDescription(String);

impl MonitorDescription {
    pub fn matches(&self, description: &str) -> bool {
        description.starts_with(&self.0)
    }
}

impl Settings {
    pub fn from_environment() -> Result<Self, SettingsError> {
        Ok(Self {
            bar_monitor: MonitorDescription(read(BAR_MONITOR)?),
            clipboard_history: read(CLIPBOARD_HISTORY)?.into(),
            panel_socket: read(PANEL_SOCKET)?.into(),
        })
    }
}

fn read(variable: &'static str) -> Result<String, SettingsError> {
    env::var(variable).map_err(|source| SettingsError { variable, source })
}

#[derive(Debug, thiserror::Error)]
#[error("{variable} must be set")]
pub struct SettingsError {
    variable: &'static str,
    #[source]
    source: VarError,
}
