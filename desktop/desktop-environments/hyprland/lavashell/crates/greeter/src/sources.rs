// SPDX-License-Identifier: GPL-3.0-only
use async_channel::Receiver;
use futures_lite::future;
use hyprland_shell_data::clock;
use hyprland_shell_data::power::{self, PowerCommand};
use hyprland_unlock_scene::CheckOutcome;
use hyprland_unlock_screens::MonitorReading;
use jiff::ZonedDateTime;
use lavashell::prelude::MessageSender;
use zbus::Connection;

pub enum Reading {
    Checked(CheckOutcome),
    Clock(ZonedDateTime),
    Monitors(MonitorReading),
}

impl From<MonitorReading> for Reading {
    fn from(reading: MonitorReading) -> Self {
        Self::Monitors(reading)
    }
}

pub fn follow(readings: &MessageSender<Reading>, power_commands: Receiver<PowerCommand>) {
    let clock = clock::follow(|now| {
        if let Err(failure) = readings.send(Reading::Clock(now)) {
            log::debug!("a clock reading arrived after the greeter ended: {failure}");
        }
    });
    let power = async {
        match Connection::system().await {
            Ok(system) => power::obey(&system, power_commands).await,
            Err(failure) => {
                log::warn!("the system bus cannot be reached to restart or shut down: {failure}");
            }
        }
    };
    async_io::block_on(future::zip(clock, power));
}
