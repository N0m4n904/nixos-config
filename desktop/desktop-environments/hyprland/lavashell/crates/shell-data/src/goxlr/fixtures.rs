// SPDX-License-Identifier: GPL-3.0-only
use super::messages::ChannelVolumes;
use super::{Fader, FaderName, Mixer, MuteState, OutputChannel};
use std::collections::BTreeMap;

/// A mixer with Music on fader C, and Game and Sample on none.
pub fn mixer(music: u8, muted: bool) -> Mixer {
    let fader = |name, muted| Fader {
        name,
        silencing: MuteState::MutedToX,
        muted,
    };
    Mixer {
        serial: "S200000000CQK".to_owned(),
        faders: BTreeMap::from([
            (OutputChannel::Chat, fader(FaderName::B, false)),
            (OutputChannel::Music, fader(FaderName::C, muted)),
        ]),
        volumes: ChannelVolumes {
            system: 90,
            game: 128,
            chat: 140,
            music,
            sample: 60,
        },
    }
}

pub fn with_chat_at(mixer: Mixer, chat: u8) -> Mixer {
    let volumes = ChannelVolumes {
        chat,
        ..mixer.volumes
    };
    Mixer { volumes, ..mixer }
}
