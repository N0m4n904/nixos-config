// SPDX-License-Identifier: GPL-3.0-only
use crate::dock::shown::IconCache;
use crate::sources::pictures;
use hyprland_ipc::{Instance, RequestError, WindowAddress, WindowSize};
use hyprland_shell_data::apps::{App, AppCatalog, AppIcon};
use lavashell::prelude::Image;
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
    pub size: WindowSize,
    pub picture: Option<Image>,
}

impl AsRef<App> for ShownApp {
    fn as_ref(&self) -> &App {
        &self.app
    }
}

pub struct OverviewSources<'a> {
    pub instance: &'a Instance,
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
        Some((self.apps.iter())
            .map(|app| ShownApp {
                icon: (app.icon.as_ref())
                    .and_then(|icon| self.icons.get(icon).cloned().flatten()),
                app: app.clone(),
            })
            .collect())
    }
}

impl OverviewSources<'_> {
    pub fn shown_windows(
        &self,
        catalog: &AppCatalog,
        icons: &mut IconCache,
    ) -> Result<Vec<ShownWindow>, RequestError> {
        let mut clients = self.instance.clients()?;
        clients.sort_by_key(|client| client.focus_history);
        Ok((clients.into_iter())
            .map(|client| {
                let app = catalog.app_of_window(&client.class);
                ShownWindow {
                    address: client.address,
                    title: client.title,
                    icon: app.as_ref().and_then(|app| icons.image_of(app)),
                    app_name: app.map_or(client.class, |app| app.name),
                    size: client.size,
                    picture: None,
                }
            })
            .collect())
    }
}

pub fn keep_earlier_pictures(windows: &mut [ShownWindow], earlier: &[ShownWindow]) {
    for window in windows {
        window.picture = (earlier.iter())
            .find(|shown| shown.address == window.address)
            .and_then(|shown| shown.picture.clone());
    }
}
