// SPDX-License-Identifier: GPL-3.0-only
use super::arrangement::{Arrangement, DockTile};
use crate::main_monitor::MainMonitorWindows;
use crate::sources::pictures;
use hyprland_ipc::{Instance, MonitorDescription};
use hyprland_shell_data::apps::{App, AppCatalog, DesktopId};
use lavashell::prelude::Image;
use std::collections::HashMap;

#[derive(Clone)]
pub struct ShownDock {
    pub tiles: Vec<ShownTile>,
    pub window_beneath_shown: bool,
}

#[derive(Clone)]
pub struct ShownTile {
    pub tile: DockTile,
    pub icon: Option<Image>,
}

pub struct DockSources<'a> {
    pub instance: &'a Instance,
    pub catalog: &'a AppCatalog,
    pub pinned: &'a [App],
    pub monitor: &'a MonitorDescription,
}

impl DockSources<'_> {
    pub fn shown_dock(&self, windows: &MainMonitorWindows, icons: &mut IconCache) -> ShownDock {
        let arrangement = Arrangement::of(self.pinned, windows, |class| {
            self.catalog.app_of_window(class)
        });
        let tiles = (arrangement.tiles.into_iter())
            .map(|tile| ShownTile {
                icon: icons.image_of(&tile.app),
                tile,
            })
            .collect();
        ShownDock {
            tiles,
            window_beneath_shown: arrangement.window_beneath_shown,
        }
    }
}

#[derive(Default)]
pub struct IconCache(HashMap<DesktopId, Option<Image>>);

impl IconCache {
    pub fn image_of(&mut self, app: &App) -> Option<Image> {
        (self.0.entry(app.id.clone()))
            .or_insert_with(|| app.icon.as_ref().and_then(pictures::app_icon))
            .clone()
    }
}
