// SPDX-License-Identifier: GPL-3.0-only
use crate::dock::shown::IconCache;
use crate::sources::pictures;
use hyprland_ipc::{
    Client, Instance, Monitor, MonitorLayout, RequestError, WindowAddress, WindowSize, Workspace,
};
use hyprland_shell_data::apps::{App, AppCatalog, AppIcon};
use hyprland_wallpaper::WallpaperFiles;
use lavashell::prelude::{Dp, Image, Size};
use std::collections::HashMap;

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
    pub output: Option<String>,
    pub hidden_workspace: Option<String>,
    pub size: Size,
    pub reaches_onto_monitor: bool,
}

impl ShownWindow {
    pub fn label(&self) -> String {
        match &self.hidden_workspace {
            Some(workspace) => format!("{}, workspace {workspace}", self.title),
            None => self.title.clone(),
        }
    }
}

pub fn windows_on<'a>(windows: &'a [ShownWindow], output: Option<&str>) -> Vec<&'a ShownWindow> {
    (windows.iter())
        .filter(|window| output.is_some() && window.output.as_deref() == output)
        .collect()
}

impl AsRef<App> for ShownApp {
    fn as_ref(&self) -> &App {
        &self.app
    }
}

pub struct OverviewSources<'a> {
    pub instance: &'a Instance,
    pub wallpaper: &'a WallpaperFiles,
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
    ) -> Result<Vec<ShownWindow>, RequestError> {
        let mut clients = self.instance.clients()?;
        clients.sort_by_key(|client| client.focus_history);
        Ok((clients.into_iter())
            .map(|client| {
                let app = catalog.app_of_window(&client.class);
                let monitor = (monitors.iter()).find(|monitor| monitor.id == client.monitor);
                ShownWindow {
                    output: monitor.map(|monitor| monitor.name.clone()),
                    hidden_workspace: (monitor)
                        .and_then(|monitor| hidden_workspace(&client.workspace, monitor)),
                    size: logical_size(client.size),
                    reaches_onto_monitor: monitor
                        .is_some_and(|monitor| reaches_onto(&client, &monitor.layout)),
                    monitor: monitor.map(|monitor| monitor.display_name().to_owned()),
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

fn hidden_workspace(workspace: &Workspace, monitor: &Monitor) -> Option<String> {
    match workspace {
        Workspace::Normal(workspace) if workspace.id != monitor.active_workspace.id => {
            Some(workspace.name.clone())
        }
        Workspace::Normal(_) | Workspace::Special { .. } => None,
    }
}

// Hyprland never answers the capture of a window that lies outside its monitor
// (https://github.com/hyprwm/Hyprland/blob/v0.57.2/src/managers/screenshare/ScreenshareManager.cpp).
fn reaches_onto(client: &Client, monitor: &MonitorLayout) -> bool {
    let (origin, monitor) = (monitor.origin(), monitor.logical_size());
    let overlaps = |start: i32, length: u32, monitor_start: i32, monitor_length: f64| {
        let start = f64::from(start) - f64::from(monitor_start);
        start < monitor_length && start + f64::from(length) > 0.0
    };
    overlaps(client.at.x, client.size.width, origin.x, monitor.width)
        && overlaps(client.at.y, client.size.height, origin.y, monitor.height)
}

fn logical_size(size: WindowSize) -> Size {
    Size::new(
        Dp::new(f64::from(size.width)),
        Dp::new(f64::from(size.height)),
    )
}

pub fn keep_earlier_pictures(windows: &mut [ShownWindow], earlier: &[ShownWindow]) {
    for window in windows {
        window.picture = (earlier.iter())
            .find(|shown| shown.address == window.address)
            .and_then(|shown| shown.picture.clone());
    }
}
