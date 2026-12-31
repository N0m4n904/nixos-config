// SPDX-License-Identifier: GPL-3.0-only
mod channel_level;
#[cfg(test)]
pub mod fixtures;
mod link;
mod messages;
#[cfg(test)]
mod tests;

pub use channel_level::{ChannelLevel, Movement};
pub use messages::MixerChange;

use async_channel::{Receiver, Sender};
use futures_lite::future::{self, Boxed};
use messages::ChannelVolumes;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::convert::Infallible;

const SINK_START: &str = "alsa_output.usb-TC-Helicon_GoXLR";
const SINK_DEVICE_START: &str = "HiFi__";
const SINK_END: &str = "__sink";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum OutputChannel {
    System,
    Game,
    Chat,
    Music,
    Sample,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FaderName {
    A,
    B,
    C,
    D,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MuteState {
    Unmuted,
    MutedToX,
    MutedToAll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fader {
    name: FaderName,
    silencing: MuteState,
    pub muted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mixer {
    serial: String,
    faders: BTreeMap<OutputChannel, Fader>,
    volumes: ChannelVolumes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MixerCommand {
    serial: String,
    change: MixerChange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MixerReading {
    Mixer(Option<Mixer>),
    ChangeRefused,
}

impl OutputChannel {
    // The names of the UCM devices, which PipeWire names the sinks after.
    // https://github.com/alsa-project/alsa-ucm-conf/blob/master/ucm2/USB-Audio/GoXLR/GoXLR-HiFi.conf (checked 2026-12-31)
    pub fn of_sink(sink: &str) -> Option<Self> {
        let (_, device) = sink
            .strip_prefix(SINK_START)?
            .rsplit_once(SINK_DEVICE_START)?;
        match device.strip_suffix(SINK_END)? {
            "Speaker" => Some(Self::System),
            "Line1" => Some(Self::Game),
            "Line2" => Some(Self::Music),
            "Line3" => Some(Self::Sample),
            "Headphones" => Some(Self::Chat),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Game => "Game",
            Self::Chat => "Chat",
            Self::Music => "Music",
            Self::Sample => "Sample",
        }
    }
}

impl Fader {
    pub const fn muting(self, muted: bool) -> MixerChange {
        let state = if muted {
            self.silencing
        } else {
            MuteState::Unmuted
        };
        MixerChange::SetFaderMuteState(self.name, state)
    }
}

impl Mixer {
    pub fn fader(&self, channel: OutputChannel) -> Option<Fader> {
        self.faders.get(&channel).copied()
    }

    pub const fn volume(&self, channel: OutputChannel) -> u8 {
        self.volumes.of(channel)
    }

    pub fn command(&self, change: MixerChange) -> MixerCommand {
        MixerCommand {
            serial: self.serial.clone(),
            change,
        }
    }
}

pub struct MixerConnection {
    commands: Sender<MixerCommand>,
    readings: Receiver<MixerReading>,
    running: Boxed<Infallible>,
}

impl MixerConnection {
    pub fn open() -> Self {
        let (commands, commanded) = async_channel::unbounded();
        let (reported, readings) = async_channel::unbounded();
        Self {
            commands,
            readings,
            running: Box::pin(link::follow(commanded, reported)),
        }
    }

    pub async fn next_reading(&mut self) -> MixerReading {
        let running = async { match self.running.as_mut().await {} };
        let reading = async {
            match self.readings.recv().await {
                Ok(reading) => reading,
                Err(ended) => {
                    log::error!("the GoXLR is no longer followed: {ended}");
                    future::pending().await
                }
            }
        };
        future::or(running, reading).await
    }

    pub fn send(&self, command: MixerCommand) {
        if let Err(refusal) = self.commands.try_send(command) {
            log::error!("the GoXLR is no longer followed: {refusal}");
        }
    }
}
