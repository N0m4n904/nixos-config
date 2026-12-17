// SPDX-License-Identifier: GPL-3.0-only
use hyprland_ipc::{Instance, WindowAddress};
use lavashell::errors::message_chain;
use std::sync::mpsc::Receiver;

pub fn close_requested(instance: &Instance, requests: Receiver<WindowAddress>) {
    for address in requests {
        if let Err(error) = instance.close_window(address) {
            log::warn!("the window {address} stays open: {}", message_chain(error));
        }
    }
}
