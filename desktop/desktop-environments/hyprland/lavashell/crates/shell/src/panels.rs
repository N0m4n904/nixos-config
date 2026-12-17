// SPDX-License-Identifier: GPL-3.0-only
use std::io::{self, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Bluetooth,
    Network,
    Audio,
    QuickSettings,
}

pub struct PanelSocket {
    path: PathBuf,
}

impl PanelSocket {
    pub const fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn toggle(&self, panel: Panel) {
        if let Err(failure) = self.send(panel) {
            log::warn!(
                "the {panel:?} panel cannot be toggled through {}: {failure}",
                self.path.display()
            );
        }
    }

    fn send(&self, panel: Panel) -> io::Result<()> {
        let mut socket = UnixStream::connect(&self.path)?;
        writeln!(socket, "{}", spelling(panel))
    }
}

fn spelling(panel: Panel) -> &'static str {
    match panel {
        Panel::Bluetooth => "bluetooth",
        Panel::Network => "network",
        Panel::Audio => "audio",
        Panel::QuickSettings => "quick-settings",
    }
}
