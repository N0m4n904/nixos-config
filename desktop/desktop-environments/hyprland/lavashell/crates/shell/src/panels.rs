// SPDX-License-Identifier: GPL-3.0-only
mod audio;
mod bluetooth;
mod host;
mod network;
mod page_parts;
mod page_stack;
mod quick_settings;
mod socket;
#[cfg(test)]
mod tests;

pub use host::{focus_grab, layer};
pub use socket::PanelSocket;

use lavashell::prelude::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Panel {
    Bluetooth,
    Network,
    Audio,
    QuickSettings,
}

#[derive(Clone)]
pub struct OpenPanels(State<Vec<Panel>>);

impl OpenPanels {
    pub fn new() -> Self {
        Self(State::new(Vec::new()))
    }

    pub fn close_all(&self) {
        self.0.set(Vec::new());
    }

    fn toggle(&self, panel: Panel) {
        self.0.update(|open| {
            if open.contains(&panel) {
                open.retain(|shown| *shown != panel);
            } else {
                open.push(panel);
            }
        });
    }

    fn is_open(&self, panel: Panel) -> bool {
        self.0.with(|open| open.contains(&panel))
    }

    fn any_open(&self) -> bool {
        self.0.with(|open| !open.is_empty())
    }

    fn peek_any_open(&self) -> bool {
        self.0.peek_with(|open| !open.is_empty())
    }
}

pub struct PanelRouter {
    pub open: OpenPanels,
    pub socket: PanelSocket,
}

impl PanelRouter {
    pub fn toggle(&self, panel: Panel) {
        if host::hosts(panel) {
            self.open.toggle(panel);
        } else {
            self.socket.toggle(panel);
        }
    }
}
