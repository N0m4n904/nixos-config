// SPDX-License-Identifier: GPL-3.0-only
use crate::clipboard_history::{self, OpenRequest};
use crate::panels::{Panel, PanelSocket};
use crate::window_commands::WindowCommand;
use async_channel::Sender;
use hyprland_shell_data::audio::AudioCommand;
use hyprland_shell_data::media::MediaCommand;
use hyprland_shell_data::tray::TrayCommand;
use std::fmt::Debug;
use std::rc::Rc;
use std::sync::mpsc::{self, SyncSender};

#[derive(Clone)]
pub struct Actions(Rc<Senders>);

pub struct Senders {
    pub media: Sender<MediaCommand>,
    pub tray: Sender<TrayCommand>,
    pub audio: mpsc::Sender<AudioCommand>,
    pub clipboard_history: SyncSender<OpenRequest>,
    pub panels: PanelSocket,
    pub windows: SyncSender<WindowCommand>,
}

impl Actions {
    pub fn new(senders: Senders) -> Self {
        Self(Rc::new(senders))
    }

    pub fn media(&self, command: MediaCommand) {
        report_refusal(self.0.media.try_send(command), command);
    }

    pub fn tray(&self, command: TrayCommand) {
        let described = format!("{command:?}");
        report_refusal(self.0.tray.try_send(command), described);
    }

    pub fn audio(&self, command: AudioCommand) {
        report_refusal(self.0.audio.send(command), command);
    }

    pub fn open_clipboard_history(&self) {
        clipboard_history::request_opening(&self.0.clipboard_history);
    }

    pub fn toggle_panel(&self, panel: Panel) {
        self.0.panels.toggle(panel);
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
