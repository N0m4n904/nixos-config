// SPDX-License-Identifier: GPL-3.0-only
use crate::settings::ScreenSettings;
use hyprland_ipc::{Instance, Monitor, WindowEvent};
use hyprland_wallpaper::{MonitorPixels, PreparedWallpapers, Wallpaper};
use lavashell::errors::message_chain;
use lavashell::prelude::{Image, MessageSender, PixelSize};
use std::collections::HashMap;

const SHARP_PERCENT: u32 = 100;

#[derive(Clone)]
pub struct ScreenWallpaper {
    pub backdrop: Image,
    pub sharp: Image,
}

pub enum MonitorReading {
    Wallpapers(HashMap<String, ScreenWallpaper>),
    MainMonitorPresent(bool),
}

fn screen_wallpaper(wallpaper: &Wallpaper, pixels: PixelSize) -> Option<ScreenWallpaper> {
    Some(ScreenWallpaper {
        backdrop: wallpaper.backdrop(pixels)?,
        sharp: wallpaper.covering_share(pixels, SHARP_PERCENT)?,
    })
}

pub fn follow<R: From<MonitorReading>>(settings: &ScreenSettings, readings: &MessageSender<R>) {
    let instance = match Instance::from_environment() {
        Ok(instance) => instance,
        Err(failure) => {
            log::warn!("monitors cannot be followed: {}", message_chain(failure));
            return;
        }
    };
    let mut wallpapers =
        (settings.wallpaper.clone()).map(|file| PreparedWallpapers::new(file, screen_wallpaper));
    let mut report = |monitors: &[Monitor]| {
        let present = settings.main_monitor.as_ref().is_some_and(|main| {
            monitors
                .iter()
                .any(|monitor| main.matches(&monitor.description))
        });
        let mut sent = readings.send(MonitorReading::MainMonitorPresent(present).into());
        let pixels: Vec<_> = monitors.iter().map(MonitorPixels::from).collect();
        if let Some(prepared) = wallpapers
            .as_mut()
            .and_then(|wallpapers| wallpapers.changed(&pixels))
        {
            sent = sent.and(readings.send(MonitorReading::Wallpapers(prepared).into()));
        }
        sent.is_ok()
    };
    let read_monitors = || {
        instance
            .monitors()
            .inspect_err(|failure| {
                log::warn!("the monitors cannot be read: {}", message_chain(failure));
            })
            .unwrap_or_default()
    };
    if !report(&read_monitors()) {
        return;
    }
    let events = match instance.events() {
        Ok(events) => events,
        Err(failure) => {
            log::warn!(
                "monitor changes cannot be followed: {}",
                message_chain(failure)
            );
            return;
        }
    };
    for event in events {
        match event {
            Ok(Ok(WindowEvent::MonitorsChanged)) => {
                if !report(&read_monitors()) {
                    return;
                }
            }
            Ok(_) => {}
            Err(failure) => {
                log::warn!("monitor changes stopped: {}", message_chain(failure));
                return;
            }
        }
    }
}
