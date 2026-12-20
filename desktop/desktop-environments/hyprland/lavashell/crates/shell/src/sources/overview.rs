// SPDX-License-Identifier: GPL-3.0-only
use super::{Reading, pictures, send};
use crate::dock::shown::IconCache;
use crate::overview::shown::{
    ListedApps, OverviewSources, ShownWindow, monitor_pixels, prepared_wallpaper,
};
use hyprland_ipc::{Monitor, RequestError};
use hyprland_shell_data::apps::AppCatalog;
use hyprland_shell_data::window_capture::{PictureBounds, WindowCapture};
use hyprland_wallpaper::PreparedWallpapers;
use lavashell::errors::message_chain;
use lavashell::prelude::MessageSender;
use std::num::NonZeroU32;
use std::sync::mpsc::Receiver;

// The workspace preview draws a window filling the 3440 pixel wide main monitor 1445 pixels wide;
// search results draw pictures at most 320 logical pixels high, sharp up to scale 2.
const PICTURE_BOUNDS: PictureBounds = PictureBounds {
    width: side(1600),
    height: side(800),
};

#[derive(Clone, Copy, Debug)]
pub enum OverviewRequest {
    Opened,
    MonitorsChanged,
}

const fn side(pixels: u32) -> NonZeroU32 {
    match NonZeroU32::new(pixels) {
        Some(side) => side,
        None => NonZeroU32::MIN,
    }
}

pub fn follow_overview(
    sources: &OverviewSources<'_>,
    requests: &Receiver<OverviewRequest>,
    readings: &MessageSender<Reading>,
) {
    let mut apps = ListedApps::default();
    let mut list_apps = || {
        let catalog = AppCatalog::read_installed();
        if let Some(shown) = apps.changed(&catalog) {
            send(readings, Reading::OverviewApps(shown));
        }
        catalog
    };
    drop(list_apps());
    let mut icons = IconCache::default();
    let mut wallpapers = PreparedWallpapers::new(sources.wallpaper.to_owned(), prepared_wallpaper);
    let mut prepare_wallpapers = |monitors: &[Monitor]| {
        let monitors: Vec<_> = monitors.iter().map(monitor_pixels).collect();
        if let Some(prepared) = wallpapers.changed(&monitors) {
            send(readings, Reading::OverviewWallpapers(prepared));
        }
    };
    prepare_wallpapers(&read_monitors(sources));
    let mut capture = None;
    for request in requests {
        let monitors = read_monitors(sources);
        prepare_wallpapers(&monitors);
        if let OverviewRequest::Opened = request {
            let catalog = list_apps();
            let shown = sources.shown_windows(&catalog, &mut icons, &monitors);
            report_windows(shown, &mut capture, readings);
        }
    }
}

fn read_monitors(sources: &OverviewSources<'_>) -> Vec<Monitor> {
    (sources.monitors())
        .inspect_err(|failure| {
            log::warn!("the monitors cannot be read: {}", message_chain(failure));
        })
        .unwrap_or_default()
}

fn report_windows(
    shown: Result<Vec<ShownWindow>, RequestError>,
    capture: &mut Option<WindowCapture>,
    readings: &MessageSender<Reading>,
) {
    match shown {
        Ok(windows) => send(readings, Reading::OverviewWindows(windows)),
        Err(failure) => {
            log::warn!(
                "the open windows cannot be listed: {}",
                message_chain(failure)
            );
            return;
        }
    }
    *capture = capture.take().or_else(connect_capture);
    let captured = capture.as_mut().map(|capture: &mut WindowCapture| {
        capture.capture_windows(PICTURE_BOUNDS, |window, picture| match picture {
            Ok(picture) => {
                if let Some(picture) = pictures::window_picture(picture) {
                    send(readings, Reading::WindowPicture { window, picture });
                }
            }
            Err(failure) => log::debug!("{window} has no picture: {}", message_chain(failure)),
        })
    });
    if let Some(Err(broken)) = captured {
        log::warn!("{}", message_chain(broken));
        *capture = None;
    }
}

fn connect_capture() -> Option<WindowCapture> {
    WindowCapture::connect()
        .inspect_err(|failure| {
            log::warn!("windows cannot be pictured: {}", message_chain(failure));
        })
        .ok()
}
