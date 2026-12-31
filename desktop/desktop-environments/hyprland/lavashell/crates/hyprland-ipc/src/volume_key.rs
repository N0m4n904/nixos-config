// SPDX-License-Identifier: GPL-3.0-only
const RAISE: &str = env!("HYPRLAND_VOLUME_RAISE_EVENT");
const LOWER: &str = env!("HYPRLAND_VOLUME_LOWER_EVENT");
const MUTE: &str = env!("HYPRLAND_VOLUME_MUTE_EVENT");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeKey {
    Raise,
    Lower,
    Mute,
}

impl VolumeKey {
    pub(crate) fn of_event(event: &str) -> Option<Self> {
        match event {
            RAISE => Some(Self::Raise),
            LOWER => Some(Self::Lower),
            MUTE => Some(Self::Mute),
            _ => None,
        }
    }
}
