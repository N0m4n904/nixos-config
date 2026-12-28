// SPDX-License-Identifier: GPL-3.0-only
use crate::window_commands::CommandLines;
use hyprland_desktop_visibility::{VisibilityFile, VisibilityFileUnset};
use hyprland_ipc::MonitorDescription;
use hyprland_shell_data::apps::{DesktopId, DesktopIdRefusal};
use hyprland_shell_data::clipboard::ClipboardPrograms;
use hyprland_wallpaper::{WallpaperFiles, WallpaperUnset};
use std::env::{self, VarError};

const BAR_MONITOR: &str = "HYPRLAND_SHELL_BAR_MONITOR";
const CLIPHIST: &str = "HYPRLAND_SHELL_CLIPHIST";
const WL_COPY: &str = "HYPRLAND_SHELL_WL_COPY";
const DOCK_APPS: &str = "HYPRLAND_SHELL_DOCK_APPS";
const APP_LAUNCH: &str = "HYPRLAND_SHELL_APP_LAUNCH";
const FILE_LAUNCH: &str = "HYPRLAND_SHELL_FILE_LAUNCH";
const DOCK_APPS_SEPARATOR: char = ':';

pub struct Settings {
    pub bar_monitor: MonitorDescription,
    pub clipboard_programs: ClipboardPrograms,
    pub dock_apps: Vec<DesktopId>,
    pub command_lines: CommandLines,
    pub wallpaper: WallpaperFiles,
    pub desktop_visibility: VisibilityFile,
}

impl Settings {
    pub fn from_environment() -> Result<Self, SettingsError> {
        Ok(Self {
            bar_monitor: MonitorDescription(read(BAR_MONITOR)?),
            clipboard_programs: ClipboardPrograms {
                cliphist: read(CLIPHIST)?.into(),
                wl_copy: read(WL_COPY)?.into(),
            },
            dock_apps: dock_apps(&read(DOCK_APPS)?)?,
            command_lines: CommandLines {
                app_launch: read(APP_LAUNCH)?,
                file_launch: read(FILE_LAUNCH)?,
            },
            wallpaper: WallpaperFiles::from_environment()?,
            desktop_visibility: VisibilityFile::from_environment()?,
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
    #[error(transparent)]
    Wallpaper(#[from] WallpaperUnset),
    #[error(transparent)]
    DesktopVisibility(#[from] VisibilityFileUnset),
    #[error("{DOCK_APPS} lists an app that is no desktop file name")]
    DockApp(#[source] DesktopIdRefusal),
}
