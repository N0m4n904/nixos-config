// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use std::collections::VecDeque;

// The daemon takes a fader for moved by hand again once its motor is this close to the volume that
// was set, and a fader at rest reports a volume next to its own after every reconnection.
// https://github.com/GoXLR-on-Linux/goxlr-utility/blob/v1.2.4/daemon/src/device.rs (checked 2026-12-31)
const REST_TOLERANCE: u8 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Origin {
    Set,
    Moved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    AtRest,
    ByHand,
}

/// The volume of one channel, told apart by whether the shell set it or a hand moved the fader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelLevel {
    shown: u8,
    resting_at: u8,
    reported: u8,
    origin: Origin,
    unconfirmed: VecDeque<u8>,
}

impl ChannelLevel {
    pub const fn new(volume: u8) -> Self {
        Self {
            shown: volume,
            resting_at: volume,
            reported: volume,
            origin: Origin::Set,
            unconfirmed: VecDeque::new(),
        }
    }

    pub const fn shown(&self) -> u8 {
        self.shown
    }

    pub fn set(&mut self, volume: u8) {
        self.unconfirmed.push_back(volume);
        self.rest_at(volume);
    }

    pub fn observe(&mut self, volume: u8) -> Movement {
        if volume == self.reported {
            return Movement::AtRest;
        }
        self.reported = volume;
        if let Some(confirmed) = self.unconfirmed.iter().position(|set| *set == volume) {
            drop(self.unconfirmed.drain(..=confirmed));
            if self.unconfirmed.is_empty() {
                self.rest_at(volume);
            }
            return Movement::AtRest;
        }
        if volume.abs_diff(self.resting_at) > REST_TOLERANCE {
            self.rest_at(volume);
            self.origin = Origin::Moved;
            return Movement::ByHand;
        }
        if self.origin == Origin::Moved {
            self.shown = volume;
        }
        Movement::AtRest
    }

    const fn rest_at(&mut self, volume: u8) {
        self.shown = volume;
        self.resting_at = volume;
        self.origin = Origin::Set;
    }
}
