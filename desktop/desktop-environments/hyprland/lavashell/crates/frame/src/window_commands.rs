// SPDX-License-Identifier: GPL-3.0-only
use hyprland_ipc::{Instance, RequestError, WindowAddress};
use lavashell::errors::message_chain;
use std::sync::mpsc::Receiver;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowCommand {
    Close(WindowAddress),
}

impl WindowCommand {
    fn carry_out(self, instance: &Instance) -> Result<(), RequestError> {
        match self {
            Self::Close(address) => instance.close_window(address),
        }
    }
}

pub fn carry_out_requested(instance: &Instance, commands: Receiver<WindowCommand>) {
    for command in commands {
        if let Err(error) = command.carry_out(instance) {
            log::warn!("{command:?} was not carried out: {}", message_chain(error));
        }
    }
}
