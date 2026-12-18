// SPDX-License-Identifier: GPL-3.0-only
use hyprland_ipc::{BarOpening, Client, FrameMode, WindowAddress, WindowFrameMode};
use std::collections::{BTreeMap, BTreeSet};

pub const FRAME_APP_ID: &str = env!("HYPRLAND_FRAME_APP_ID");

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FramedWindows {
    windows: BTreeMap<WindowAddress, KnownWindow>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct KnownWindow {
    title: String,
    mode: Option<FrameMode>,
    opening: Option<BarOpening>,
}

impl FramedWindows {
    pub fn listed(clients: Vec<Client>, modes: Vec<WindowFrameMode>) -> Self {
        let modes: BTreeMap<_, _> = (modes.into_iter())
            .map(|framed| (framed.address, framed.mode))
            .collect();
        Self {
            windows: (clients.into_iter())
                .filter(|client| client.class != FRAME_APP_ID)
                .map(|client| {
                    let known = KnownWindow {
                        title: client.title,
                        mode: modes.get(&client.address).copied(),
                        opening: None,
                    };
                    (client.address, known)
                })
                .collect(),
        }
    }

    #[must_use]
    pub fn with_openings_of(mut self, earlier: &Self) -> Self {
        for (address, known) in &mut self.windows {
            known.opening = (earlier.windows.get(address)).and_then(|earlier| earlier.opening);
        }
        self
    }

    pub fn retitle(&mut self, address: WindowAddress, title: String) {
        if let Some(known) = self.windows.get_mut(&address) {
            known.title = title;
        }
    }

    pub fn reframe(&mut self, address: WindowAddress, mode: FrameMode) {
        if let Some(known) = self.windows.get_mut(&address) {
            known.mode = Some(mode);
        }
    }

    pub fn turn_bar(&mut self, address: WindowAddress, opening: BarOpening) {
        if let Some(known) = self.windows.get_mut(&address) {
            known.opening = Some(opening);
        }
    }

    pub fn addresses(&self) -> BTreeSet<WindowAddress> {
        (self.windows.iter())
            .filter(|(_, known)| matches!(known.mode, Some(FrameMode::Lens | FrameMode::Grip)))
            .map(|(&address, _)| address)
            .collect()
    }

    pub fn title(&self, address: WindowAddress) -> Option<&str> {
        (self.windows.get(&address)).map(|known| known.title.as_str())
    }

    pub fn mode(&self, address: WindowAddress) -> Option<FrameMode> {
        (self.windows.get(&address)).and_then(|known| known.mode)
    }

    pub fn opening(&self, address: WindowAddress) -> Option<BarOpening> {
        (self.windows.get(&address)).and_then(|known| known.opening)
    }
}

#[cfg(test)]
mod tests;
