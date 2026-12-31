// SPDX-License-Identifier: GPL-3.0-only
//! What the daemon of goxlr-utility 1.2.4 exchanges over its websocket.
//! <https://github.com/GoXLR-on-Linux/goxlr-utility/blob/v1.2.4/ipc/src/lib.rs> (checked 2026-12-31)
#[cfg(test)]
mod tests;

use super::{Fader, FaderName, Mixer, MuteState, OutputChannel};
use json_patch::Patch;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
pub struct Request {
    pub id: u64,
    pub data: DaemonRequest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum DaemonRequest {
    GetStatus,
    Command(String, MixerChange),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum MixerChange {
    SetVolume(OutputChannel, u8),
    SetFaderMuteState(FaderName, MuteState),
}

#[derive(Debug, Deserialize)]
pub struct Response {
    pub data: DaemonResponse,
}

#[derive(Debug, Deserialize)]
pub enum DaemonResponse {
    Ok,
    Error(String),
    Status(Value),
    Patch(Patch),
}

#[derive(Debug, Deserialize)]
pub struct DaemonStatus {
    mixers: BTreeMap<String, MixerStatus>,
}

#[derive(Debug, Deserialize)]
struct MixerStatus {
    fader_status: BTreeMap<FaderName, FaderStatus>,
    levels: Levels,
}

#[derive(Debug, Deserialize)]
struct FaderStatus {
    channel: AssignedChannel,
    mute_type: MuteFunction,
    mute_state: MuteState,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum AssignedChannel {
    Output(OutputChannel),
    Other(IgnoredAny),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
enum MuteFunction {
    All,
    #[serde(other)]
    SomeOutputs,
}

#[derive(Debug, Deserialize)]
struct Levels {
    volumes: ChannelVolumes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ChannelVolumes {
    pub(super) system: u8,
    pub(super) game: u8,
    pub(super) chat: u8,
    pub(super) music: u8,
    pub(super) sample: u8,
}

impl ChannelVolumes {
    pub const fn of(self, channel: OutputChannel) -> u8 {
        match channel {
            OutputChannel::System => self.system,
            OutputChannel::Game => self.game,
            OutputChannel::Chat => self.chat,
            OutputChannel::Music => self.music,
            OutputChannel::Sample => self.sample,
        }
    }
}

impl DaemonStatus {
    /// The mixer with the lowest serial number, as sinks do not tell which mixer they belong to.
    pub fn into_mixer(self) -> Option<Mixer> {
        let (serial, status) = self.mixers.into_iter().next()?;
        let faders = (status.fader_status.into_iter())
            .filter_map(|(name, fader)| fader.on_output(name))
            .collect();
        Some(Mixer {
            serial,
            faders,
            volumes: status.levels.volumes,
        })
    }
}

impl FaderStatus {
    fn on_output(self, name: FaderName) -> Option<(OutputChannel, Fader)> {
        let AssignedChannel::Output(channel) = self.channel else {
            return None;
        };
        // A fader whose button mutes for all outputs reports MutedToX when the button is pressed.
        // https://github.com/GoXLR-on-Linux/goxlr-utility/blob/v1.2.4/daemon/src/device.rs (checked 2026-12-31)
        let silencing = match self.mute_type {
            MuteFunction::All => MuteState::MutedToX,
            MuteFunction::SomeOutputs => MuteState::MutedToAll,
        };
        let muted = self.mute_state == MuteState::MutedToAll || self.mute_state == silencing;
        let fader = Fader {
            name,
            silencing,
            muted,
        };
        Some((channel, fader))
    }
}
