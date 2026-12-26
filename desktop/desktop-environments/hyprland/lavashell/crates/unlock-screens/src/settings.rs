// SPDX-License-Identifier: GPL-3.0-only
use hyprland_wallpaper::WallpaperFiles;
use lavashell::errors::message_chain;
use std::env;

const MAIN_MONITOR: &str = "HYPRLAND_UNLOCK_MONITOR";

#[derive(Clone, Debug)]
pub struct MonitorDescription(pub String);

impl MonitorDescription {
    #[must_use]
    pub fn matches(&self, description: &str) -> bool {
        description.starts_with(&self.0)
    }
}

pub struct ScreenSettings {
    pub wallpaper: Option<WallpaperFiles>,
    pub main_monitor: Option<MonitorDescription>,
}

impl ScreenSettings {
    #[must_use]
    pub fn from_environment() -> Self {
        let wallpaper = WallpaperFiles::from_environment()
            .inspect_err(|unset| log::warn!("no wallpaper is shown: {}", message_chain(unset)))
            .ok();
        let main_monitor = env::var(MAIN_MONITOR).ok().map(MonitorDescription);
        if main_monitor.is_none() {
            log::warn!("{MAIN_MONITOR} is not set, so every monitor shows the password field");
        }
        Self {
            wallpaper,
            main_monitor,
        }
    }
}
