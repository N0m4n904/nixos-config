// SPDX-License-Identifier: GPL-3.0-only
mod control;

use crate::audio::{AudioCommand, DefaultOutput};
use crate::goxlr::{MixerConnection, MixerReading};
use crate::quantity::Fraction;
use async_channel::Receiver;
use control::{Effect, VolumeControl};
use futures_lite::future;
use std::sync::mpsc;

const FULL_PERCENT: f64 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volume {
    percent: f64,
    pub muted: bool,
}

impl Volume {
    #[must_use]
    pub fn of(level: u32, full_level: u32, muted: bool) -> Self {
        Self {
            percent: f64::from(level) * FULL_PERCENT / f64::from(full_level),
            muted,
        }
    }

    #[must_use]
    pub const fn percent(self) -> f64 {
        self.percent
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutputVolume {
    pub output: String,
    pub on_goxlr: bool,
    pub volume: Volume,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DefaultVolume {
    Output(OutputVolume),
    GoxlrNotConnected,
}

impl DefaultVolume {
    #[must_use]
    pub const fn volume(&self) -> Option<Volume> {
        match self {
            Self::Output(output) => Some(output.volume),
            Self::GoxlrNotConnected => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeStep {
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeCommand {
    Step(VolumeStep),
    Set(Fraction),
    ToggleMute,
}

#[derive(Clone, Debug, PartialEq)]
pub enum VolumeReading {
    Volume(Option<DefaultVolume>),
    PopupWanted,
}

enum Input {
    Commanded(VolumeCommand),
    DefaultOutput(Option<DefaultOutput>),
    Goxlr(MixerReading),
}

pub async fn follow(
    commands: Receiver<VolumeCommand>,
    default_outputs: Receiver<Option<DefaultOutput>>,
    audio: &mpsc::Sender<AudioCommand>,
    report: impl Fn(VolumeReading),
) {
    let mut control = VolumeControl::default();
    let mut goxlr = None::<MixerConnection>;
    loop {
        let commanded = async { commands.recv().await.ok().map(Input::Commanded) };
        let output = async {
            match default_outputs.recv().await {
                Ok(output) => Some(Input::DefaultOutput(output)),
                Err(ended) => {
                    log::debug!("the default output is no longer followed: {ended}");
                    future::pending().await
                }
            }
        };
        let mixer = async {
            match &mut goxlr {
                Some(connection) => Some(Input::Goxlr(connection.next_reading().await)),
                None => future::pending().await,
            }
        };
        let Some(input) = future::or(commanded, future::or(output, mixer)).await else {
            return;
        };
        let effects = match input {
            Input::Commanded(command) => control.obey(command),
            Input::DefaultOutput(output) => {
                let effects = control.take_output(output);
                goxlr = (control.needs_goxlr())
                    .then(|| goxlr.take().unwrap_or_else(MixerConnection::open));
                effects
            }
            Input::Goxlr(MixerReading::Mixer(mixer)) => control.take_mixer(mixer),
            Input::Goxlr(MixerReading::ChangeRefused) => control.forget_unconfirmed(),
        };
        for effect in effects {
            match effect {
                Effect::Computer(command) => {
                    if let Err(refusal) = audio.send(command) {
                        log::error!("the volume cannot be changed: {refusal}");
                    }
                }
                Effect::Goxlr(command) => {
                    if let Some(goxlr) = &goxlr {
                        goxlr.send(command);
                    }
                }
                Effect::Report(reading) => report(reading),
            }
        }
    }
}
