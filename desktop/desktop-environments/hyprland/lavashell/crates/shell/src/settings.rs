// SPDX-License-Identifier: GPL-3.0-only
use crate::window_commands::CommandLines;
use hyprland_ipc::{SpecialWorkspace, SpecialWorkspaceRefusal};
use hyprland_shell_data::apps::{DesktopId, DesktopIdRefusal};
use lavashell::prelude::{MonitorInfo, State};
use std::env::{self, VarError};
use std::path::PathBuf;

const BAR_MONITOR: &str = "HYPRLAND_SHELL_BAR_MONITOR";
const CLIPBOARD_HISTORY: &str = "HYPRLAND_SHELL_CLIPBOARD_HISTORY";
const PANEL_SOCKET: &str = "HYPRLAND_SHELL_PANEL_SOCKET";
const DOCK_APPS: &str = "HYPRLAND_SHELL_DOCK_APPS";
const APP_LAUNCH: &str = "HYPRLAND_SHELL_APP_LAUNCH";
const LAUNCHER: &str = "HYPRLAND_SHELL_LAUNCHER";
const MINIMIZED_WORKSPACE: &str = "HYPRLAND_SHELL_MINIMIZED_WORKSPACE";
const DOCK_APPS_SEPARATOR: char = ':';

pub struct Settings {
    pub bar_monitor: MonitorDescription,
    pub clipboard_history: PathBuf,
    pub panel_socket: PathBuf,
    pub dock_apps: Vec<DesktopId>,
    pub command_lines: CommandLines,
    pub minimized_workspace: SpecialWorkspace,
}

#[derive(Clone, Debug)]
pub struct MonitorDescription(String);

impl MonitorDescription {
    pub fn matches(&self, description: &str) -> bool {
        description.starts_with(&self.0)
    }

    pub fn shows(&self, output: &State<MonitorInfo>) -> bool {
        output.peek_with(|output| {
            (output.description.as_deref()).is_some_and(|description| self.matches(description))
        })
    }
}

impl Settings {
    pub fn from_environment() -> Result<Self, SettingsError> {
        Ok(Self {
            bar_monitor: MonitorDescription(read(BAR_MONITOR)?),
            clipboard_history: read(CLIPBOARD_HISTORY)?.into(),
            panel_socket: read(PANEL_SOCKET)?.into(),
            dock_apps: dock_apps(&read(DOCK_APPS)?)?,
            command_lines: CommandLines {
                app_launch: read(APP_LAUNCH)?,
                launcher: read(LAUNCHER)?,
            },
            minimized_workspace: (read(MINIMIZED_WORKSPACE)?.parse())
                .map_err(SettingsError::MinimizedWorkspace)?,
        })
    }
}

fn dock_apps(list: &str) -> Result<Vec<DesktopId>, SettingsError> {
    (list.split(DOCK_APPS_SEPARATOR))
        .filter(|file_name| !file_name.is_empty())
        .map(DesktopId::from_file_name)
        .collect::<Result<_, _>>()
        .map_err(SettingsError::DockApp)
}

fn read(variable: &'static str) -> Result<String, SettingsError> {
    env::var(variable).map_err(|source| SettingsError::Unset { variable, source })
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("{variable} must be set")]
    Unset {
        variable: &'static str,
        #[source]
        source: VarError,
    },
    #[error("{DOCK_APPS} lists an app that is no desktop file name")]
    DockApp(#[source] DesktopIdRefusal),
    #[error("{MINIMIZED_WORKSPACE} names no special workspace")]
    MinimizedWorkspace(#[source] SpecialWorkspaceRefusal),
}
