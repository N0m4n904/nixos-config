// SPDX-License-Identifier: GPL-3.0-only
pub mod pictures;

use crate::actions::BusSenders;
use crate::dock::shown::ShownDock;
use crate::hyprland_watch::HyprlandLost;
use async_channel::Receiver;
use async_executor::{LocalExecutor, Task};
use futures_lite::future;
use hyprland_shell_data::audio::{self, AudioCommand, AudioReading, Output, Volume};
use hyprland_shell_data::battery::{self, Battery};
use hyprland_shell_data::bluetooth::{self, Bluetooth, BluetoothCommand};
use hyprland_shell_data::clock;
use hyprland_shell_data::media::{self, MediaCommand, NowPlaying};
use hyprland_shell_data::network::{self, JoinAttempt, Network, NetworkCommand};
use hyprland_shell_data::notifications::{self, Notification, NotificationCommand};
use hyprland_shell_data::power::{self, PowerCommand};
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
    NetworkJoin(JoinAttempt),
    Bluetooth(Option<Bluetooth>),
    Media(Option<ShownMedia>),
    Volume(Option<Volume>),
    AudioOutputs(Option<Vec<Output>>),
    Tray(Vec<ShownTrayItem>),
    TrayMenu(TrayMenu),
    Dock(ShownDock),
    Notifications(Vec<ShownNotification>),
    FocusedMonitor(String),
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

#[derive(Clone)]
pub struct ShownNotification {
    pub notification: Notification,
    pub icon: Option<Image>,
}

pub fn bus_channels() -> (BusSenders, BusCommands) {
    let (media, media_commands) = async_channel::unbounded();
    let (tray, tray_commands) = async_channel::unbounded();
    let (network, network_commands) = async_channel::unbounded();
    let (bluetooth, bluetooth_commands) = async_channel::unbounded();
    let (power, power_commands) = async_channel::unbounded();
    let senders = BusSenders {
        media,
        tray,
        network,
        bluetooth,
        power,
    };
    let commands = BusCommands {
        session: SessionCommands {
            media: media_commands,
            tray: tray_commands,
        },
        system: SystemCommands {
            network: network_commands,
            bluetooth: bluetooth_commands,
            power: power_commands,
        },
    };
    (senders, commands)
}

pub struct BusCommands {
    pub session: SessionCommands,
    pub system: SystemCommands,
}

pub struct SessionCommands {
    pub media: Receiver<MediaCommand>,
    pub tray: Receiver<TrayCommand>,
}

pub struct SystemCommands {
    pub network: Receiver<NetworkCommand>,
    pub bluetooth: Receiver<BluetoothCommand>,
    pub power: Receiver<PowerCommand>,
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
        tasks.extend(follow_session(
            &executor,
            session,
            readings,
            commands.session,
        ));
    }
    if let Some(system) = &system {
        tasks.extend(follow_system(&executor, system, readings, commands.system));
    }
    if let Ok(never) = async_io::block_on(executor.run(stopped.recv())) {
        match never {}
    }
    drop(tasks);
}

pub fn serve_notifications(
    readings: &MessageSender<Reading>,
    commands: Receiver<NotificationCommand>,
    stopped: &Receiver<Infallible>,
) {
    let Some(session) = connect("session", async_io::block_on(Connection::session())) else {
        return;
    };
    let serving = notifications::serve(&session, commands, |open| {
        let shown = open.into_iter().map(ShownNotification::new).collect();
        send(readings, Reading::Notifications(shown));
    });
    let stopping = async {
        if let Ok(never) = stopped.recv().await {
            match never {}
        }
    };
    async_io::block_on(future::or(serving, stopping));
}

pub fn follow_audio(readings: &MessageSender<Reading>, commands: &mpsc::Receiver<AudioCommand>) {
    let readings = readings.clone();
    let report = move |reading| {
        let reading = match reading {
            AudioReading::Volume(volume) => Reading::Volume(volume),
            AudioReading::Outputs(outputs) => Reading::AudioOutputs(outputs),
        };
        send(&readings, reading);
    };
    if let Err(failure) = audio::follow(commands, report) {
        log::warn!("audio cannot be shown: {}", message_chain(failure));
    }
}

fn follow_session<'a>(
    executor: &LocalExecutor<'a>,
    session: &'a Connection,
    readings: &'a MessageSender<Reading>,
    commands: SessionCommands,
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
    commands: SystemCommands,
) -> [Task<()>; 4] {
    [
        executor.spawn(battery::follow(system, |battery| {
            send(readings, Reading::Battery(battery));
        })),
        executor.spawn(network::follow(
            system,
            commands.network,
            |network| send(readings, Reading::Network(network)),
            |attempt| send(readings, Reading::NetworkJoin(attempt)),
        )),
        executor.spawn(bluetooth::follow(system, commands.bluetooth, |bluetooth| {
            send(readings, Reading::Bluetooth(bluetooth));
        })),
        executor.spawn(power::obey(system, commands.power)),
    ]
}

impl ShownMedia {
    fn new(playing: NowPlaying) -> Self {
        let art = playing.art.as_deref().and_then(pictures::album_art);
        Self { playing, art }
    }
}

impl ShownNotification {
    fn new(notification: Notification) -> Self {
        let icon = (notification.content.app_icon.as_ref()).and_then(pictures::app_icon);
        Self { notification, icon }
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
