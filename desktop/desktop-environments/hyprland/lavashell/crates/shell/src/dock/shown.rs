// SPDX-License-Identifier: GPL-3.0-only
use super::arrangement::{Arrangement, Desktop, DockTile};
use crate::settings::MonitorDescription;
use crate::sources::pictures;
use hyprland_ipc::{Instance, RequestError, SpecialWorkspace};
use hyprland_shell_data::apps::{App, AppCatalog, DesktopId};
use lavashell::prelude::Image;
use std::collections::HashMap;

#[derive(Clone)]
pub struct ShownDock {
    pub tiles: Vec<ShownTile>,
    pub fullscreen_shown: bool,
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
    pub minimized: &'a SpecialWorkspace,
    pub monitor: &'a MonitorDescription,
}

impl DockSources<'_> {
    pub fn shown_dock(&self, icons: &mut IconCache) -> Result<ShownDock, RequestError> {
        let clients = self.instance.clients()?;
        let monitors = self.instance.monitors()?;
        let shown_workspace = (monitors.iter())
            .find(|monitor| self.monitor.matches(&monitor.description))
            .map(|monitor| &monitor.active_workspace);
        let desktop = Desktop {
            clients: &clients,
            shown_workspace,
            minimized: self.minimized,
        };
        let arrangement = Arrangement::of(self.pinned, &desktop, |class| {
            self.catalog.app_of_window(class)
        });
        let tiles = (arrangement.tiles.into_iter())
            .map(|tile| ShownTile {
                icon: icons.image_of(&tile.app),
                tile,
            })
            .collect();
        Ok(ShownDock {
            tiles,
            fullscreen_shown: arrangement.fullscreen_shown,
        })
    }
}

#[derive(Default)]
pub struct IconCache(HashMap<DesktopId, Option<Image>>);

impl IconCache {
    fn image_of(&mut self, app: &App) -> Option<Image> {
        (self.0.entry(app.id.clone()))
            .or_insert_with(|| app.icon.as_ref().and_then(pictures::app_icon))
            .clone()
    }
}
