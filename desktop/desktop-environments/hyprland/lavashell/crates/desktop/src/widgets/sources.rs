// SPDX-License-Identifier: GPL-3.0-only
use super::WindowReporter;
use futures_lite::future;
use hyprland_shell_data::clock;
use hyprland_shell_data::disks::{self, Disk};
use hyprland_shell_data::vitals::{self, Vitals};
use hyprland_widget_cover::WindowAreas;
use jiff::ZonedDateTime;
use lavashell::prelude::MessageSender;

pub enum WidgetReading {
    Clock(ZonedDateTime),
    Sample {
        vitals: Vitals,
        fullest_disk: Option<Disk>,
    },
    Windows(WindowAreas),
}

// Hyprland tells nobody while a window is dragged, so the windows are read with every sample.
pub fn follow(readings: &MessageSender<WidgetReading>, windows: &WindowReporter) {
    let samples = vitals::follow(|vitals| {
        windows.report();
        let fullest_disk = disks::fullest();
        send(
            readings,
            WidgetReading::Sample {
                vitals,
                fullest_disk,
            },
        );
    });
    let clock = clock::follow(|now| send(readings, WidgetReading::Clock(now)));
    let ((), ()) = async_io::block_on(future::zip(samples, clock));
}

pub fn send(readings: &MessageSender<WidgetReading>, reading: WidgetReading) {
    if let Err(refusal) = readings.send(reading) {
        log::debug!("the desktop ended before its widgets: {refusal}");
    }
}
