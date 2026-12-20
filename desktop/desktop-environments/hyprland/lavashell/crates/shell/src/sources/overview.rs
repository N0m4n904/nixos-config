// SPDX-License-Identifier: GPL-3.0-only
use super::{Reading, pictures, send};
use crate::dock::shown::IconCache;
use crate::overview::shown::{ListedApps, OverviewSources, PreparedWallpaper};
use hyprland_shell_data::apps::AppCatalog;
use hyprland_shell_data::window_capture::{PictureBounds, WindowCapture};
use lavashell::errors::message_chain;
use lavashell::prelude::MessageSender;
use std::num::NonZeroU32;
use std::sync::mpsc::Receiver;

// Window pictures are drawn at most 320 logical pixels high; this stays sharp up to scale 2 for
// windows up to twice as wide as high.
const PICTURE_BOUNDS: PictureBounds = PictureBounds {
    width: side(1280),
    height: side(640),
};

#[derive(Clone, Debug)]
pub struct OverviewOpened {
    pub output: Option<String>,
}

const fn side(pixels: u32) -> NonZeroU32 {
    match NonZeroU32::new(pixels) {
        Some(side) => side,
        None => NonZeroU32::MIN,
    }
}

pub fn follow_overview(
    sources: &OverviewSources<'_>,
    requests: &Receiver<OverviewOpened>,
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
    let mut wallpaper = PreparedWallpaper::default();
    let mut capture = None;
    for OverviewOpened { output } in requests {
        let catalog = list_apps();
        match sources.shown_windows(&catalog, &mut icons) {
            Ok(windows) => send(readings, Reading::OverviewWindows(windows)),
            Err(failure) => {
                log::warn!(
                    "the open windows cannot be listed: {}",
                    message_chain(failure)
                );
                continue;
            }
        }
        match sources.monitor_named(output.as_deref()) {
            Ok(monitor) => {
                let prepared = (monitor.as_ref())
                    .and_then(|monitor| wallpaper.changed(sources.wallpaper, monitor));
                if let Some(prepared) = prepared {
                    send(readings, Reading::OverviewWallpaper(prepared));
                }
            }
            Err(failure) => log::warn!(
                "the monitor of the overview cannot be read: {}",
                message_chain(failure)
            ),
        }
        capture = capture.or_else(connect_capture);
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
            capture = None;
        }
    }
}

fn connect_capture() -> Option<WindowCapture> {
    WindowCapture::connect()
        .inspect_err(|failure| {
            log::warn!("windows cannot be pictured: {}", message_chain(failure));
        })
        .ok()
}
