// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
#[cfg(test)]
mod tests;

mod monitors;
mod settings;

use hyprland_unlock_scene::{UnlockScene, compose_column, compose_side};
use hyprland_wallpaper::draw_backdrop;
use lavashell::prelude::*;
pub use monitors::{MonitorReading, ScreenWallpaper, follow};
pub use settings::{MonitorDescription, ScreenSettings};
use std::collections::HashMap;

// The unlock scene on every monitor: the password column on the main monitor, the blurred
// wallpaper on the others.
#[derive(Clone)]
pub struct UnlockScreens {
    scene: UnlockScene,
    main_monitor: Option<MonitorDescription>,
    main_present: State<bool>,
    wallpapers: State<HashMap<String, ScreenWallpaper>>,
}

impl UnlockScreens {
    #[must_use]
    pub fn new(scene: UnlockScene, main_monitor: Option<MonitorDescription>) -> Self {
        Self {
            scene,
            main_monitor,
            main_present: State::new(false),
            wallpapers: State::new(HashMap::new()),
        }
    }

    pub fn take(&self, reading: MonitorReading) {
        match reading {
            MonitorReading::Wallpapers(wallpapers) => self.wallpapers.set(wallpapers),
            MonitorReading::MainMonitorPresent(present) => self.main_present.set(present),
        }
    }

    pub fn compose(&self, ui: &mut Ui, monitor: Option<&MonitorInfo>) {
        let wallpaper = (monitor.and_then(|info| info.name.as_ref())).and_then(|name| {
            self.wallpapers
                .with(|wallpapers| wallpapers.get(name).cloned())
        });
        let backdrop = |ui: &mut Ui, fade: Modifier| {
            if let Some(wallpaper) = &wallpaper {
                let size = ui.viewport().size;
                ui.image(
                    wallpaper.sharp.clone(),
                    size,
                    ImageFit::cover(),
                    Modifier::new(),
                );
            }
            draw_backdrop(
                ui,
                wallpaper.as_ref().map(|wallpaper| &wallpaper.backdrop),
                fade,
            );
        };
        let description = monitor.and_then(|info| info.description.as_deref());
        if shows_column(
            self.main_monitor.as_ref(),
            self.main_present.get(),
            description,
        ) {
            compose_column(ui, &self.scene, backdrop);
        } else {
            compose_side(ui, &self.scene, backdrop);
        }
    }
}

// The password must stay reachable, so every monitor shows the password field when the main
// monitor is not set or not connected.
fn shows_column(
    main: Option<&MonitorDescription>,
    main_present: bool,
    description: Option<&str>,
) -> bool {
    main.is_none_or(|main| !main_present || description.is_some_and(|shown| main.matches(shown)))
}
