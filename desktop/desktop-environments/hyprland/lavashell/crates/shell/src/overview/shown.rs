// SPDX-License-Identifier: GPL-3.0-only
use crate::dock::shown::IconCache;
use crate::sources::pictures;
use hyprland_ipc::{Instance, RequestError, WindowAddress, WindowSize};
use hyprland_shell_data::apps::{App, AppCatalog};
use lavashell::prelude::Image;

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
    pub catalog: &'a AppCatalog,
}

impl OverviewSources<'_> {
    pub fn shown_apps(&self) -> Vec<ShownApp> {
        (self.catalog.shown_apps().into_iter())
            .map(|app| ShownApp {
                icon: app.icon.as_ref().and_then(pictures::grid_app_icon),
                app,
            })
            .collect()
    }

    pub fn shown_windows(&self, icons: &mut IconCache) -> Result<Vec<ShownWindow>, RequestError> {
        let mut clients = self.instance.clients()?;
        clients.sort_by_key(|client| client.focus_history);
        Ok((clients.into_iter())
            .map(|client| {
                let app = self.catalog.app_of_window(&client.class);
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
