// SPDX-License-Identifier: GPL-3.0-only
use async_channel::Receiver;
use futures_lite::future;
use hyprland_shell_data::clock;
use hyprland_shell_data::media::{self, MediaCommand};
use hyprland_shell_data::notifications::{NotificationArrival, follow_arrivals};
use hyprland_unlock_scene::{CheckOutcome, ShownMedia};
use hyprland_unlock_screens::MonitorReading;
use jiff::ZonedDateTime;
use lavashell::prelude::{Image, MessageSender};
use zbus::Connection;

const APP_ICON_PIXELS: u16 = 96;

pub enum Reading {
    Checked(CheckOutcome),
    Clock(ZonedDateTime),
    Media(Option<ShownMedia>),
    Arrival(NotificationArrival, Option<Image>),
    Monitors(MonitorReading),
}

impl From<MonitorReading> for Reading {
    fn from(reading: MonitorReading) -> Self {
        Self::Monitors(reading)
    }
}

pub fn follow(readings: &MessageSender<Reading>, media_commands: Receiver<MediaCommand>) {
    let send = |reading| {
        if let Err(failure) = readings.send(reading) {
            log::debug!("a reading arrived after the lock screen ended: {failure}");
        }
    };
    let clock = clock::follow(|now| send(Reading::Clock(now)));
    let session = async {
        let session = match Connection::session().await {
            Ok(session) => session,
            Err(failure) => {
                log::warn!(
                    "the session bus cannot be reached, so media and notifications stay hidden: {failure}"
                );
                return future::pending().await;
            }
        };
        let media = media::follow(&session, media_commands, |playing| {
            send(Reading::Media(playing.map(|playing| {
                ShownMedia {
                    art: playing
                        .art
                        .as_deref()
                        .and_then(hyprland_pictures::encoded_file),
                    playing,
                }
            })));
        });
        let arrivals = follow_arrivals(&session, |arrival| {
            let icon = (arrival.app_icon.as_ref())
                .and_then(|icon| hyprland_pictures::app_icon(icon, APP_ICON_PIXELS));
            send(Reading::Arrival(arrival, icon));
        });
        future::zip(media, arrivals).await;
    };
    async_io::block_on(future::zip(clock, session));
}
