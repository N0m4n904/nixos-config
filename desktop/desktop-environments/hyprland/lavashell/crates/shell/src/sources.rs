// SPDX-License-Identifier: GPL-3.0-only
pub mod pictures;

use crate::dock::watch::{HyprlandLost, ShownDock};
use async_channel::Receiver;
use async_executor::{LocalExecutor, Task};
use hyprland_shell_data::audio::{self, AudioCommand, Volume};
use hyprland_shell_data::battery::{self, Battery};
use hyprland_shell_data::bluetooth::{self, Bluetooth};
use hyprland_shell_data::clock;
use hyprland_shell_data::media::{self, MediaCommand, NowPlaying};
use hyprland_shell_data::network::{self, Network};
use hyprland_shell_data::tray::{self, TrayCommand, TrayItem, TrayMenu};
use hyprland_shell_data::vitals::{self, Vitals};
use jiff::ZonedDateTime;
use lavashell::errors::message_chain;
use lavashell::prelude::{Image, MessageSender};
use std::convert::Infallible;
use std::sync::mpsc;
use zbus::Connection;

pub enum Reading {
    Vitals(Vitals),
    Clock(ZonedDateTime),
    Battery(Option<Battery>),
    Network(Option<Network>),
    Bluetooth(Option<Bluetooth>),
    Media(Option<ShownMedia>),
    Volume(Option<Volume>),
    Tray(Vec<ShownTrayItem>),
    TrayMenu(TrayMenu),
    Dock(ShownDock),
    HyprlandLost(HyprlandLost),
}

#[derive(Clone)]
pub struct ShownMedia {
    pub playing: NowPlaying,
    pub art: Option<Image>,
}

#[derive(Clone)]
pub struct ShownTrayItem {
    pub item: TrayItem,
    pub icon: Option<Image>,
}

pub struct BusCommands {
    pub media: Receiver<MediaCommand>,
    pub tray: Receiver<TrayCommand>,
}

pub fn follow_all(
    readings: &MessageSender<Reading>,
    commands: BusCommands,
    stopped: &Receiver<Infallible>,
) {
    let session = connect("session", async_io::block_on(Connection::session()));
    let system = connect("system", async_io::block_on(Connection::system()));
    let executor = LocalExecutor::new();
    let mut tasks: Vec<Task<()>> = vec![
        executor.spawn(vitals::follow(|vitals| {
            send(readings, Reading::Vitals(vitals));
        })),
        executor.spawn(clock::follow(|now| send(readings, Reading::Clock(now)))),
    ];
    if let Some(session) = &session {
        tasks.extend(follow_session(&executor, session, readings, commands));
    }
    if let Some(system) = &system {
        tasks.extend(follow_system(&executor, system, readings));
    }
    if let Ok(never) = async_io::block_on(executor.run(stopped.recv())) {
        match never {}
    }
    drop(tasks);
}

pub fn follow_volume(readings: &MessageSender<Reading>, commands: &mpsc::Receiver<AudioCommand>) {
    let readings = readings.clone();
    let report = move |volume| send(&readings, Reading::Volume(volume));
    if let Err(failure) = audio::follow(commands, report) {
        log::warn!("the volume cannot be shown: {}", message_chain(failure));
    }
}

fn follow_session<'a>(
    executor: &LocalExecutor<'a>,
    session: &'a Connection,
    readings: &'a MessageSender<Reading>,
    commands: BusCommands,
) -> [Task<()>; 2] {
    let media = media::follow(session, commands.media, |playing| {
        send(readings, Reading::Media(playing.map(ShownMedia::new)));
    });
    let tray = tray::follow(
        session,
        commands.tray,
        |items| {
            send(
                readings,
                Reading::Tray(items.into_iter().map(ShownTrayItem::new).collect()),
            );
        },
        |menu| send(readings, Reading::TrayMenu(menu)),
    );
    [executor.spawn(media), executor.spawn(tray)]
}

fn follow_system<'a>(
    executor: &LocalExecutor<'a>,
    system: &'a Connection,
    readings: &'a MessageSender<Reading>,
) -> [Task<()>; 3] {
    [
        executor.spawn(battery::follow(system, |battery| {
            send(readings, Reading::Battery(battery));
        })),
        executor.spawn(network::follow(system, |network| {
            send(readings, Reading::Network(network));
        })),
        executor.spawn(bluetooth::follow(system, |bluetooth| {
            send(readings, Reading::Bluetooth(bluetooth));
        })),
    ]
}

impl ShownMedia {
    fn new(playing: NowPlaying) -> Self {
        let art = playing.art.as_deref().and_then(pictures::album_art);
        Self { playing, art }
    }
}

impl ShownTrayItem {
    fn new(item: TrayItem) -> Self {
        let icon = item.icon.as_ref().and_then(pictures::tray_icon);
        Self { item, icon }
    }
}

fn connect(bus: &str, connection: zbus::Result<Connection>) -> Option<Connection> {
    connection
        .inspect_err(|failure| log::warn!("the {bus} bus cannot be reached: {failure}"))
        .ok()
}

fn send(readings: &MessageSender<Reading>, reading: Reading) {
    if let Err(refusal) = readings.send(reading) {
        log::debug!("{refusal}");
    }
}
