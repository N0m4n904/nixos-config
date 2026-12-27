// SPDX-License-Identifier: GPL-3.0-only
use hyprland_desktop_visibility::{VisibilityFile, VisibilityFileUnset};
use hyprland_ipc::MonitorDescription;
use hyprland_wallpaper::{WallpaperFiles, WallpaperUnset};
use std::env::{self, VarError};

const ICON_MONITOR: &str = "HYPRLAND_DESKTOP_ICON_MONITOR";
const SHORTCUT_LAUNCH: &str = "HYPRLAND_DESKTOP_SHORTCUT_LAUNCH";

pub struct DesktopSettings {
    pub wallpaper: WallpaperFiles,
    pub desktop_visibility: VisibilityFile,
    pub icon_monitor: MonitorDescription,
    /// The command line that starts a .desktop file once the file is appended to it.
    pub shortcut_launch: String,
}

impl DesktopSettings {
    pub fn from_environment() -> Result<Self, SettingsError> {
        Ok(Self {
            wallpaper: WallpaperFiles::from_environment()?,
            desktop_visibility: VisibilityFile::from_environment()?,
            icon_monitor: MonitorDescription(read(ICON_MONITOR)?),
            shortcut_launch: read(SHORTCUT_LAUNCH)?,
        })
    }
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
}
