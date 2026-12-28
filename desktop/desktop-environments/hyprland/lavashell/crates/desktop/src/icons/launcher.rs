// SPDX-License-Identifier: GPL-3.0-only
use super::LaunchRequested;
use hyprland_ipc::Instance;
use lavashell::errors::message_chain;
use std::sync::mpsc::Receiver;

/// Has Hyprland start shortcuts, so they do not end with the desktop.
pub struct ShortcutLauncher {
    pub instance: Instance,
    pub command_line: String,
}

impl ShortcutLauncher {
    pub fn carry_out(&self, launches: Receiver<LaunchRequested>) {
        for LaunchRequested(file) in launches {
            if let Err(failure) = (self.instance).run_command_on_file(&self.command_line, &file) {
                log::warn!(
                    "{} was not opened: {}",
                    file.display(),
                    message_chain(failure)
                );
            }
        }
    }
}
