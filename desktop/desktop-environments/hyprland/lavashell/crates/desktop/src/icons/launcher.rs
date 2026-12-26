// SPDX-License-Identifier: GPL-3.0-only
use super::LaunchRequested;
use hyprland_ipc::{Instance, RequestError};
use lavashell::errors::message_chain;
use shlex::QuoteError;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

#[derive(Debug, thiserror::Error)]
enum LaunchFailed {
    #[error("the path {} is no UTF-8", .0.display())]
    NotText(PathBuf),
    #[error("the path cannot be part of a command line")]
    Unquotable(#[from] QuoteError),
    #[error("Hyprland did not run the command")]
    Hyprland(#[from] RequestError),
}

/// Has Hyprland start shortcuts, so they do not end with the desktop.
pub struct ShortcutLauncher {
    pub instance: Instance,
    pub command_line: String,
}

impl ShortcutLauncher {
    pub fn carry_out(&self, launches: Receiver<LaunchRequested>) {
        for LaunchRequested(file) in launches {
            if let Err(failure) = self.launch(&file) {
                log::warn!(
                    "{} was not opened: {}",
                    file.display(),
                    message_chain(failure)
                );
            }
        }
    }

    fn launch(&self, file: &Path) -> Result<(), LaunchFailed> {
        let path = (file.to_str()).ok_or_else(|| LaunchFailed::NotText(file.to_owned()))?;
        let quoted = shlex::try_quote(path)?;
        (self.instance).run_command(&format!("{} {quoted}", self.command_line))?;
        Ok(())
    }
}
