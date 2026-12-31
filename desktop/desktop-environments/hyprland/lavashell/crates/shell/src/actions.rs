// SPDX-License-Identifier: GPL-3.0-only
use crate::overview::Overview;
use crate::panels::{OpenPanels, Panel};
use crate::sources::overview::OverviewRequest;
use crate::sources::window_pictures::WantedPicture;
use crate::window_commands::WindowCommand;
use async_channel::Sender;
use hyprland_shell_data::audio::AudioCommand;
use hyprland_shell_data::bluetooth::BluetoothCommand;
use hyprland_shell_data::clipboard::ClipboardCommand;
use hyprland_shell_data::media::MediaCommand;
use hyprland_shell_data::network::NetworkCommand;
use hyprland_shell_data::notifications::NotificationCommand;
use hyprland_shell_data::power::PowerCommand;
use hyprland_shell_data::tray::TrayCommand;
use hyprland_shell_data::volume::VolumeCommand;
use std::fmt::Debug;
use std::rc::Rc;
use std::sync::mpsc::{self, SyncSender};

#[derive(Clone)]
pub struct Actions(Rc<Senders>);

pub struct Senders {
    pub bus: BusSenders,
    pub audio: mpsc::Sender<AudioCommand>,
    pub volume: Sender<VolumeCommand>,
    pub clipboard: mpsc::Sender<ClipboardCommand>,
    pub notifications: Sender<NotificationCommand>,
    pub panels: OpenPanels,
    pub overview: Overview,
    pub overview_requests: mpsc::Sender<OverviewRequest>,
    pub wanted_pictures: Sender<Vec<WantedPicture>>,
    pub windows: SyncSender<WindowCommand>,
}

pub struct BusSenders {
    pub media: Sender<MediaCommand>,
    pub tray: Sender<TrayCommand>,
    pub network: Sender<NetworkCommand>,
    pub bluetooth: Sender<BluetoothCommand>,
    pub power: Sender<PowerCommand>,
}

impl Actions {
    pub fn new(senders: Senders) -> Self {
        Self(Rc::new(senders))
    }

    pub fn media(&self, command: MediaCommand) {
        report_refusal(self.0.bus.media.try_send(command), command);
    }

    pub fn tray(&self, command: TrayCommand) {
        let described = format!("{command:?}");
        report_refusal(self.0.bus.tray.try_send(command), described);
    }

    pub fn network(&self, command: NetworkCommand) {
        let described = format!("{command:?}");
        report_refusal(self.0.bus.network.try_send(command), described);
    }

    pub fn bluetooth(&self, command: BluetoothCommand) {
        let described = format!("{command:?}");
        report_refusal(self.0.bus.bluetooth.try_send(command), described);
    }

    pub fn power(&self, command: PowerCommand) {
        report_refusal(self.0.bus.power.try_send(command), command);
    }

    pub fn audio(&self, command: AudioCommand) {
        report_refusal(self.0.audio.send(command), command);
    }

    pub fn volume(&self, command: VolumeCommand) {
        report_refusal(self.0.volume.try_send(command), command);
    }

    pub fn notification(&self, command: NotificationCommand) {
        report_refusal(self.0.notifications.try_send(command), command);
    }

    pub fn clipboard(&self, command: ClipboardCommand) {
        report_refusal(self.0.clipboard.send(command), command);
    }

    pub fn toggle_panel(&self, panel: Panel) {
        self.0.panels.toggle(panel);
    }

    pub fn toggle_overview(&self) {
        self.0.overview.toggle();
    }

    pub fn read_overview(&self) {
        let opened = OverviewRequest::Opened;
        report_refusal(self.0.overview_requests.send(opened), opened);
    }

    pub fn picture_windows(&self, wanted: Vec<WantedPicture>) {
        let described = format!("{wanted:?}");
        report_refusal(self.0.wanted_pictures.try_send(wanted), described);
    }

    pub fn window(&self, command: WindowCommand) {
        let described = format!("{command:?}");
        report_refusal(self.0.windows.send(command), described);
    }
}

fn report_refusal<E: Debug>(result: Result<(), E>, command: impl Debug) {
    if let Err(refusal) = result {
        log::error!("{command:?} cannot be carried out: {refusal:?}");
    }
}
