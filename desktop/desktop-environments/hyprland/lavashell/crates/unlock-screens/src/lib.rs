// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
#[cfg(test)]
mod tests;

mod monitors;
mod settings;

use hyprland_glass_text::{GlassLines, GlassOrder, WrittenGlass};
use hyprland_ipc::MonitorDescription;
use hyprland_unlock_scene::{UnlockScene, compose_column};
use hyprland_wallpaper::draw_wallpaper;
use lavashell::prelude::*;
pub use monitors::{MonitorReading, follow};
pub use settings::ScreenSettings;
use std::collections::HashMap;
use std::sync::mpsc::Sender;

// The unlock scene on every monitor: the password column on the main monitor, only
// the wallpaper on the others.
#[derive(Clone)]
pub struct UnlockScreens {
    scene: UnlockScene,
    main_monitor: Option<MonitorDescription>,
    main_present: State<bool>,
    wallpapers: State<HashMap<String, Image>>,
    lines: GlassLines,
}

impl UnlockScreens {
    #[must_use]
    pub fn new(
        scene: UnlockScene,
        main_monitor: Option<MonitorDescription>,
        glass_orders: Sender<GlassOrder>,
    ) -> Self {
        Self {
            scene,
            main_monitor,
            main_present: State::new(false),
            wallpapers: State::new(HashMap::new()),
            lines: GlassLines::new(glass_orders),
        }
    }

    pub fn take(&self, reading: MonitorReading) {
        match reading {
            MonitorReading::Wallpapers(wallpapers) => self.wallpapers.set(wallpapers),
            MonitorReading::MainMonitorPresent(present) => self.main_present.set(present),
        }
    }

    pub fn show(&self, written: WrittenGlass) {
        self.lines.show(written);
    }

    pub fn compose(&self, ui: &mut Ui, monitor: Option<&MonitorInfo>) {
        let wallpaper = (monitor.and_then(|info| info.name.as_ref())).and_then(|name| {
            self.wallpapers
                .with(|wallpapers| wallpapers.get(name).cloned())
        });
        let description = monitor.and_then(|info| info.description.as_deref());
        let shows_column = shows_column(
            self.main_monitor.as_ref(),
            self.main_present.get(),
            description,
        );
        let screen = Modifier::new().fill_max_width().fill_max_height();
        ui.stack(screen, |ui| {
            draw_wallpaper(ui, wallpaper.as_ref());
            if shows_column {
                compose_column(ui, &self.scene, &self.lines, wallpaper.as_ref());
            }
        });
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
