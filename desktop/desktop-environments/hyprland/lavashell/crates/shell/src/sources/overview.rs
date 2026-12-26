// SPDX-License-Identifier: GPL-3.0-only
use super::{Reading, send};
use crate::dock::shown::IconCache;
use crate::overview::shown::{ListedApps, OverviewSources};
use hyprland_ipc::Monitor;
use hyprland_shell_data::apps::AppCatalog;
use hyprland_wallpaper::{MonitorPixels, PreparedWallpapers, Wallpaper};
use lavashell::errors::message_chain;
use lavashell::prelude::{Image, MessageSender};
use std::sync::mpsc::Receiver;

#[derive(Clone, Copy, Debug)]
pub enum OverviewRequest {
    Opened,
    MonitorsChanged,
    WindowsChanged,
    WallpaperChanged,
}

pub fn follow_overview(
    sources: &OverviewSources<'_>,
    requests: &Receiver<OverviewRequest>,
    readings: &MessageSender<Reading>,
) {
    let mut lists = OverviewLists {
        sources,
        readings,
        apps: ListedApps::default(),
        icons: IconCache::default(),
        backdrops: PreparedWallpapers::new(sources.wallpaper.clone(), Wallpaper::backdrop),
    };
    let mut catalog = lists.report_apps();
    drop(lists.report_backdrops());
    for request in requests {
        match request {
            OverviewRequest::Opened => {
                catalog = lists.report_apps();
                let monitors = lists.report_backdrops();
                lists.report_windows(&catalog, &monitors);
            }
            OverviewRequest::MonitorsChanged => drop(lists.report_backdrops()),
            OverviewRequest::WallpaperChanged => {
                lists.backdrops.forget();
                drop(lists.report_backdrops());
            }
            OverviewRequest::WindowsChanged => {
                let monitors = lists.monitors();
                lists.report_windows(&catalog, &monitors);
            }
        }
    }
}

struct OverviewLists<'a> {
    sources: &'a OverviewSources<'a>,
    readings: &'a MessageSender<Reading>,
    apps: ListedApps,
    icons: IconCache,
    backdrops: PreparedWallpapers<Image>,
}

impl OverviewLists<'_> {
    fn report_apps(&mut self) -> AppCatalog {
        let catalog = AppCatalog::read_installed();
        if let Some(shown) = self.apps.changed(&catalog) {
            send(self.readings, Reading::OverviewApps(shown));
        }
        catalog
    }

    fn monitors(&self) -> Vec<Monitor> {
        (self.sources.monitors())
            .inspect_err(|failure| {
                log::warn!("the monitors cannot be read: {}", message_chain(failure));
            })
            .unwrap_or_default()
    }

    fn report_backdrops(&mut self) -> Vec<Monitor> {
        let monitors = self.monitors();
        let pixels: Vec<_> = monitors.iter().map(MonitorPixels::from).collect();
        if let Some(prepared) = self.backdrops.changed(&pixels) {
            send(self.readings, Reading::OverviewBackdrops(prepared));
        }
        monitors
    }

    fn report_windows(&mut self, catalog: &AppCatalog, monitors: &[Monitor]) {
        match (self.sources).shown_windows(catalog, &mut self.icons, monitors) {
            Ok(windows) => send(self.readings, Reading::OverviewWindows(windows)),
            Err(failure) => log::warn!(
                "the open windows cannot be listed: {}",
                message_chain(failure)
            ),
        }
    }
}
