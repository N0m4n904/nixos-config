// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use super::{
    DefaultVolume, FULL_PERCENT, OutputVolume, Volume, VolumeCommand, VolumeReading, VolumeStep,
};
use crate::audio::{AudioCommand, DefaultOutput};
use crate::goxlr::{ChannelLevel, Mixer, MixerChange, MixerCommand, Movement, OutputChannel};
use crate::quantity::Fraction;

const STEP_PERCENT: f64 = 5.0;
const UNNAMED_OUTPUT: &str = "Audio output";

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    Computer(AudioCommand),
    Goxlr(MixerCommand),
    Report(VolumeReading),
}

#[derive(Debug)]
struct ConnectedChannel {
    mixer: Mixer,
    level: ChannelLevel,
}

#[derive(Debug)]
enum Controlled {
    Computer,
    Goxlr {
        channel: OutputChannel,
        connected: Option<ConnectedChannel>,
    },
}

/// Decides whether the volume of the default output belongs to the computer or to a mixer.
#[derive(Debug, Default)]
pub struct VolumeControl {
    default: Option<(DefaultOutput, Controlled)>,
}

impl VolumeControl {
    pub const fn needs_goxlr(&self) -> bool {
        matches!(self.default, Some((_, Controlled::Goxlr { .. })))
    }

    pub fn take_output(&mut self, output: Option<DefaultOutput>) -> Vec<Effect> {
        let earlier = self.default.take().map(|(_, controlled)| controlled);
        self.default = output.map(|output| {
            let channel = output.sink.as_deref().and_then(OutputChannel::of_sink);
            (output, Controlled::through(channel, earlier))
        });
        vec![self.report()]
    }

    pub fn take_mixer(&mut self, mixer: Option<Mixer>) -> Vec<Effect> {
        let Some((_, Controlled::Goxlr { channel, connected })) = &mut self.default else {
            return Vec::new();
        };
        let (Some(earlier), Some(mixer)) = (connected.as_mut(), mixer.as_ref()) else {
            *connected = mixer.map(|mixer| ConnectedChannel::new(mixer, *channel));
            return vec![self.report()];
        };
        let was_muted = earlier.is_muted(*channel);
        let movement = earlier.level.observe(mixer.volume(*channel));
        earlier.mixer = mixer.clone();
        let changed = movement == Movement::ByHand || earlier.is_muted(*channel) != was_muted;
        if changed {
            self.report_with_popup()
        } else {
            vec![self.report()]
        }
    }

    pub fn forget_unconfirmed(&mut self) -> Vec<Effect> {
        if let Some((_, Controlled::Goxlr { channel, connected })) = &mut self.default
            && let Some(connected) = connected
        {
            connected.level = ChannelLevel::new(connected.mixer.volume(*channel));
        }
        vec![self.report()]
    }

    pub fn obey(&mut self, command: VolumeCommand) -> Vec<Effect> {
        match command {
            VolumeCommand::Step(step) => {
                let changes = self.step(step);
                self.followed_by_popup(changes)
            }
            VolumeCommand::Set(share) => {
                let mut effects = self.set(share);
                effects.push(self.report());
                effects
            }
            VolumeCommand::ToggleMute => {
                let changes = self.toggle_mute();
                let goxlr_reports_change =
                    (changes.iter()).any(|change| matches!(change, Effect::Goxlr(_)));
                if goxlr_reports_change {
                    changes
                } else {
                    self.followed_by_popup(changes)
                }
            }
        }
    }

    fn step(&mut self, step: VolumeStep) -> Vec<Effect> {
        let Some(volume) = self.shown().as_ref().and_then(DefaultVolume::volume) else {
            return Vec::new();
        };
        let stepped = match step {
            VolumeStep::Up => volume.percent().round() + STEP_PERCENT,
            VolumeStep::Down => volume.percent().round() - STEP_PERCENT,
        };
        let percent = stepped.clamp(0.0, FULL_PERCENT);
        let Some(share) = Fraction::from_unit(percent / FULL_PERCENT) else {
            return Vec::new();
        };
        match &mut self.default {
            Some((
                _,
                Controlled::Goxlr {
                    channel,
                    connected: Some(connected),
                },
            )) if connected.is_muted(*channel) => Vec::new(),
            Some((output, Controlled::Computer)) => {
                output.volume = Volume {
                    percent,
                    ..output.volume
                };
                vec![Effect::Computer(AudioCommand::SetVolume(share))]
            }
            Some((_, Controlled::Goxlr { .. })) | None => self.set(share),
        }
    }

    fn set(&mut self, share: Fraction) -> Vec<Effect> {
        match &mut self.default {
            Some((_, Controlled::Computer)) => {
                vec![Effect::Computer(AudioCommand::SetVolume(share))]
            }
            Some((
                _,
                Controlled::Goxlr {
                    channel,
                    connected: Some(connected),
                },
            )) => connected.set(*channel, share),
            Some((
                _,
                Controlled::Goxlr {
                    connected: None, ..
                },
            ))
            | None => Vec::new(),
        }
    }

    fn toggle_mute(&mut self) -> Vec<Effect> {
        let Some((output, controlled)) = &mut self.default else {
            return Vec::new();
        };
        let fader = match controlled {
            Controlled::Computer => None,
            Controlled::Goxlr {
                connected: None, ..
            } => return Vec::new(),
            Controlled::Goxlr {
                channel,
                connected: Some(connected),
            } => connected
                .mixer
                .fader(*channel)
                .map(|fader| (fader, &connected.mixer)),
        };
        let fader_muted = fader.is_some_and(|(fader, _)| fader.muted);
        let muting = !(output.volume.muted || fader_muted);
        let mut effects = Vec::new();
        if let Some((fader, mixer)) = fader
            && muting != fader_muted
        {
            effects.push(Effect::Goxlr(mixer.command(fader.muting(muting))));
        }
        if output.volume.muted || fader.is_none() {
            output.volume.muted = muting;
            effects.push(Effect::Computer(AudioCommand::SetMuted(muting)));
        }
        effects
    }

    fn shown(&self) -> Option<DefaultVolume> {
        let (output, controlled) = self.default.as_ref()?;
        Some(match controlled {
            Controlled::Computer => DefaultVolume::Output(OutputVolume {
                output: (output.description.as_deref())
                    .or(output.sink.as_deref())
                    .unwrap_or(UNNAMED_OUTPUT)
                    .to_owned(),
                on_goxlr: false,
                volume: output.volume,
            }),
            Controlled::Goxlr {
                connected: None, ..
            } => DefaultVolume::GoxlrNotConnected,
            Controlled::Goxlr {
                channel,
                connected: Some(connected),
            } => DefaultVolume::Output(OutputVolume {
                output: channel.name().to_owned(),
                on_goxlr: true,
                volume: Volume::of(
                    u32::from(connected.level.shown()),
                    u32::from(u8::MAX),
                    output.volume.muted || connected.is_muted(*channel),
                ),
            }),
        })
    }

    fn report(&self) -> Effect {
        Effect::Report(VolumeReading::Volume(self.shown()))
    }

    fn report_with_popup(&self) -> Vec<Effect> {
        self.followed_by_popup(Vec::new())
    }

    fn followed_by_popup(&self, mut changes: Vec<Effect>) -> Vec<Effect> {
        changes.push(self.report());
        if self.default.is_some() {
            changes.push(Effect::Report(VolumeReading::PopupWanted));
        }
        changes
    }
}

impl Controlled {
    fn through(channel: Option<OutputChannel>, earlier: Option<Self>) -> Self {
        let Some(channel) = channel else {
            return Self::Computer;
        };
        let connected = match earlier {
            Some(Self::Goxlr {
                channel: earlier,
                connected,
            }) if earlier == channel => connected,
            Some(Self::Goxlr { connected, .. }) => {
                connected.map(|connected| ConnectedChannel::new(connected.mixer, channel))
            }
            Some(Self::Computer) | None => None,
        };
        Self::Goxlr { channel, connected }
    }
}

impl ConnectedChannel {
    const fn new(mixer: Mixer, channel: OutputChannel) -> Self {
        let level = ChannelLevel::new(mixer.volume(channel));
        Self { mixer, level }
    }

    fn is_muted(&self, channel: OutputChannel) -> bool {
        (self.mixer.fader(channel)).is_some_and(|fader| fader.muted)
    }

    fn set(&mut self, channel: OutputChannel, share: Fraction) -> Vec<Effect> {
        let level = share.part_of(u32::from(u8::MAX)).map(u8::try_from);
        let Some(Ok(volume)) = level else {
            log::warn!("the volume {share:?} has no level on the GoXLR");
            return Vec::new();
        };
        let unmuting = (self.mixer.fader(channel))
            .filter(|fader| fader.muted)
            .map(|fader| fader.muting(false));
        if unmuting.is_none() && volume == self.level.shown() {
            return Vec::new();
        }
        self.level.set(volume);
        (unmuting.into_iter())
            .chain([MixerChange::SetVolume(channel, volume)])
            .map(|change| Effect::Goxlr(self.mixer.command(change)))
            .collect()
    }
}
