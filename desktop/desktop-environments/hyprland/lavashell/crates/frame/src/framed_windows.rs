// SPDX-License-Identifier: GPL-3.0-only
use hyprland_ipc::{Client, WindowAddress};
use std::collections::{BTreeMap, BTreeSet};

pub const FRAME_APP_ID: &str = "dev.anleitner.hyprland-frame";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FramedWindows {
    titles: BTreeMap<WindowAddress, String>,
}

impl FramedWindows {
    pub fn listed(clients: Vec<Client>) -> Self {
        Self {
            titles: (clients.into_iter())
                .filter(|client| client.class != FRAME_APP_ID)
                .map(|client| (client.address, client.title))
                .collect(),
        }
    }

    pub fn retitle(&mut self, address: WindowAddress, title: String) {
        if let Some(known) = self.titles.get_mut(&address) {
            *known = title;
        }
    }

    pub fn addresses(&self) -> BTreeSet<WindowAddress> {
        self.titles.keys().copied().collect()
    }

    pub fn title(&self, address: WindowAddress) -> Option<&str> {
        self.titles.get(&address).map(String::as_str)
    }
}

#[cfg(test)]
mod tests;
