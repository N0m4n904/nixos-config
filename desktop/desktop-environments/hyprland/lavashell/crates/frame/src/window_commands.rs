// SPDX-License-Identifier: GPL-3.0-only
use hyprland_ipc::{Instance, RequestError, SpecialWorkspace, WindowAddress};
use lavashell::errors::message_chain;
use std::sync::mpsc::Receiver;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowCommand {
    Close(WindowAddress),
    Minimize(WindowAddress),
}

impl WindowCommand {
    fn carry_out(
        self,
        instance: &Instance,
        minimized: &SpecialWorkspace,
    ) -> Result<(), RequestError> {
        match self {
            Self::Close(address) => instance.close_window(address),
            Self::Minimize(address) => {
                instance.move_window_to_special_workspace(address, minimized)
            }
        }
    }
}

pub fn carry_out_requested(
    instance: &Instance,
    minimized: &SpecialWorkspace,
    commands: Receiver<WindowCommand>,
) {
    for command in commands {
        if let Err(error) = command.carry_out(instance, minimized) {
            log::warn!("{command:?} was not carried out: {}", message_chain(error));
        }
    }
}
