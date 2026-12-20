// SPDX-License-Identifier: GPL-3.0-only
use crate::dock::shown::IconCache;
use crate::sources::pictures;
use hyprland_ipc::{Client, Instance, Monitor, RequestError, WindowAddress, WindowSize, Workspace};
use hyprland_shell_data::apps::{App, AppCatalog, AppIcon};
use lavashell::prelude::{Dp, Image, Rect};
use std::collections::HashMap;
use std::path::Path;

// The overview shows the workspace of its monitor at this share of the monitor's size.
pub const PREVIEW_PERCENT: u32 = 42;

#[derive(Clone)]
pub struct ShownApp {
    pub app: App,
    pub icon: Option<Image>,
}

#[derive(Clone)]
pub struct ShownWindow {
    pub address: WindowAddress,
    pub title: String,
    pub app_name: String,
    pub icon: Option<Image>,
    pub picture: Option<Image>,
    pub monitor: Option<String>,
    pub workspace_area: Option<Rect>,
}

#[derive(Clone)]
pub struct ShownWallpaper {
    pub backdrop: Image,
    pub workspace_preview: Image,
}

impl AsRef<App> for ShownApp {
    fn as_ref(&self) -> &App {
        &self.app
    }
}

pub struct OverviewSources<'a> {
    pub instance: &'a Instance,
    pub wallpaper: &'a Path,
}

#[derive(Default)]
pub struct PreparedWallpaper {
    monitor: Option<WindowSize>,
}

impl PreparedWallpaper {
    pub fn changed(&mut self, file: &Path, monitor: &Monitor) -> Option<ShownWallpaper> {
        let pixels = monitor.layout.pixel_size();
        if self.monitor == Some(pixels) {
            return None;
        }
        self.monitor = Some(pixels);
        let wallpaper = pictures::read_wallpaper(file)?;
        Some(ShownWallpaper {
            backdrop: pictures::backdrop(&wallpaper, pixels)?,
            workspace_preview: pictures::workspace_preview(&wallpaper, pixels)?,
        })
    }
}

#[derive(Default)]
pub struct ListedApps {
    apps: Vec<App>,
    icons: HashMap<AppIcon, Option<Image>>,
}

impl ListedApps {
    pub fn changed(&mut self, catalog: &AppCatalog) -> Option<Vec<ShownApp>> {
        let apps = catalog.shown_apps();
        if apps == self.apps {
            return None;
        }
        self.icons = (apps.iter().filter_map(|app| app.icon.clone()))
            .map(|icon| {
                let drawn = (self.icons.get(&icon).cloned())
                    .unwrap_or_else(|| pictures::grid_app_icon(&icon));
                (icon, drawn)
            })
            .collect();
        self.apps = apps;
        Some(
            (self.apps.iter())
                .map(|app| ShownApp {
                    icon: (app.icon.as_ref())
                        .and_then(|icon| self.icons.get(icon).cloned().flatten()),
                    app: app.clone(),
                })
                .collect(),
        )
    }
}

impl OverviewSources<'_> {
    pub fn monitors(&self) -> Result<Vec<Monitor>, RequestError> {
        self.instance.monitors()
    }

    pub fn shown_windows(
        &self,
        catalog: &AppCatalog,
        icons: &mut IconCache,
        monitors: &[Monitor],
        overview_monitor: Option<&Monitor>,
    ) -> Result<Vec<ShownWindow>, RequestError> {
        let mut clients = self.instance.clients()?;
        clients.sort_by_key(|client| client.focus_history);
        Ok((clients.into_iter())
            .map(|client| {
                let app = catalog.app_of_window(&client.class);
                let monitor = (monitors.iter())
                    .find(|monitor| monitor.id == client.monitor)
                    .map(|monitor| monitor.display_name().to_owned());
                ShownWindow {
                    workspace_area: overview_monitor
                        .and_then(|monitor| workspace_area(&client, monitor)),
                    monitor,
                    address: client.address,
                    title: client.title,
                    icon: app.as_ref().and_then(|app| icons.image_of(app)),
                    app_name: app.map_or(client.class, |app| app.name),
                    picture: None,
                }
            })
            .collect())
    }
}

fn workspace_area(client: &Client, monitor: &Monitor) -> Option<Rect> {
    let shown = matches!(&client.workspace, Workspace::Normal(workspace)
        if workspace.id == monitor.active_workspace.id);
    let origin = monitor.layout.origin();
    (shown && client.monitor == monitor.id).then(|| {
        Rect::new(
            Dp::new(f64::from(client.at.x - origin.x)),
            Dp::new(f64::from(client.at.y - origin.y)),
            Dp::new(f64::from(client.size.width)),
            Dp::new(f64::from(client.size.height)),
        )
    })
}

pub fn keep_earlier_pictures(windows: &mut [ShownWindow], earlier: &[ShownWindow]) {
    for window in windows {
        window.picture = (earlier.iter())
            .find(|shown| shown.address == window.address)
            .and_then(|shown| shown.picture.clone());
    }
}
