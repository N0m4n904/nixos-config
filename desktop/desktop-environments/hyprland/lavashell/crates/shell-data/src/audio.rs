// SPDX-License-Identifier: GPL-3.0-only
mod outputs;

pub use outputs::{App, AppId, Output, OutputId};

use crate::quantity::Fraction;
use crate::volume::Volume;
use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::introspect::SinkInfo;
use libpulse_binding::context::subscribe::InterestMaskSet;
use libpulse_binding::context::{Context, FlagSet, State};
use libpulse_binding::error::PAErr;
use libpulse_binding::mainloop::threaded::Mainloop;
use libpulse_binding::volume::{ChannelVolumes, Volume as PulseVolume};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::Receiver;

const CLIENT_NAME: &str = "hyprland-shell";
// The pulse protocol resolves this name to whatever output is the default right now.
// https://www.freedesktop.org/wiki/Software/PulseAudio/Documentation/User/CLI/ (checked 2026-12-17)
const DEFAULT_OUTPUT: &str = "@DEFAULT_SINK@";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioCommand {
    SetMuted(bool),
    SetVolume(Fraction),
    MoveApp { app: AppId, output: OutputId },
}

#[derive(Clone, Debug, PartialEq)]
pub enum AudioReading {
    DefaultOutput(Option<DefaultOutput>),
    Outputs(Option<Vec<Output>>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct DefaultOutput {
    pub sink: Option<String>,
    pub description: Option<String>,
    pub volume: Volume,
}

#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("the PulseAudio main loop of PipeWire cannot be created")]
    CreateMainloop,
    #[error("the PulseAudio main loop of PipeWire cannot start")]
    StartMainloop(#[source] PAErr),
    #[error("no PulseAudio context for PipeWire can be created")]
    CreateContext,
    #[error("PipeWire cannot be reached through its PulseAudio server")]
    Connect(#[source] PAErr),
}

pub fn follow(
    commands: &Receiver<AudioCommand>,
    report: impl Fn(AudioReading) + 'static,
) -> Result<(), AudioError> {
    let mut mainloop = Mainloop::new().ok_or(AudioError::CreateMainloop)?;
    let context = Rc::new(RefCell::new(
        Context::new(&mainloop, CLIENT_NAME).ok_or(AudioError::CreateContext)?,
    ));
    let volumes = Rc::new(Cell::new(None));
    let report = Rc::new(report);
    watch(&context, &volumes, &report);
    context
        .borrow_mut()
        .connect(None, FlagSet::NOFAIL, None)
        .map_err(AudioError::Connect)?;
    mainloop.start().map_err(AudioError::StartMainloop)?;
    for command in commands {
        mainloop.lock();
        obey(&context.borrow(), volumes.get(), command);
        mainloop.unlock();
    }
    mainloop.stop();
    Ok(())
}

fn obey(context: &Context, volumes: Option<ChannelVolumes>, command: AudioCommand) {
    let mut introspector = context.introspect();
    match (command, volumes) {
        (AudioCommand::MoveApp { app, output }, _) => {
            let move_app = introspector.move_sink_input_by_index(app.0, output.0, None);
            drop(move_app);
        }
        (AudioCommand::SetMuted(muted), _) => {
            let mute = introspector.set_sink_mute_by_name(DEFAULT_OUTPUT, muted, None);
            drop(mute);
        }
        (AudioCommand::SetVolume(_), None) => {
            log::warn!("{command:?} has no default output to act on");
        }
        (AudioCommand::SetVolume(share), Some(mut volumes)) => {
            let Some(level) = share.part_of(PulseVolume::NORMAL.0) else {
                log::warn!("the volume {share:?} has no PulseAudio level");
                return;
            };
            let Some(scaled) = volumes.scale(PulseVolume(level)) else {
                log::warn!("the volume of the default output cannot be scaled to {share:?}");
                return;
            };
            let change = introspector.set_sink_volume_by_name(DEFAULT_OUTPUT, scaled, None);
            drop(change);
        }
    }
}

fn watch(
    context: &Rc<RefCell<Context>>,
    volumes: &Rc<Cell<Option<ChannelVolumes>>>,
    report: &Rc<impl Fn(AudioReading) + 'static>,
) {
    let report_outputs = {
        let report = Rc::clone(report);
        Rc::new(move |outputs| report(AudioReading::Outputs(outputs)))
    };
    let read = {
        let (context, volumes, report) =
            (Rc::clone(context), Rc::clone(volumes), Rc::clone(report));
        move || {
            read_default_output(&context, &volumes, &report);
            if let Ok(context) = context.try_borrow() {
                outputs::read(&context, &report_outputs);
            }
        }
    };
    let read = Rc::new(read);
    let on_event = Rc::clone(&read);
    context
        .borrow_mut()
        .set_subscribe_callback(Some(Box::new(move |_, _, _| on_event())));
    let watched = Rc::clone(context);
    let lost = Rc::clone(report);
    context
        .borrow_mut()
        .set_state_callback(Some(Box::new(move || {
            let Ok(mut context) = watched.try_borrow_mut() else {
                return;
            };
            match context.get_state() {
                State::Ready => {
                    let interest = InterestMaskSet::SINK
                        | InterestMaskSet::SINK_INPUT
                        | InterestMaskSet::SERVER;
                    let subscription = context.subscribe(interest, |_| {});
                    drop(subscription);
                    drop(context);
                    read();
                }
                State::Failed | State::Terminated => {
                    log::warn!("the connection to PipeWire's PulseAudio server ended");
                    lost(AudioReading::DefaultOutput(None));
                    lost(AudioReading::Outputs(None));
                }
                State::Unconnected
                | State::Connecting
                | State::Authorizing
                | State::SettingName => {}
            }
        })));
}

fn read_default_output(
    context: &Rc<RefCell<Context>>,
    volumes: &Rc<Cell<Option<ChannelVolumes>>>,
    report: &Rc<impl Fn(AudioReading) + 'static>,
) {
    let Ok(context) = context.try_borrow() else {
        return;
    };
    let (volumes, report) = (Rc::clone(volumes), Rc::clone(report));
    let query = context
        .introspect()
        .get_sink_info_by_name(DEFAULT_OUTPUT, move |result| match result {
            ListResult::Item(sink) => {
                volumes.set(Some(sink.volume));
                report(AudioReading::DefaultOutput(Some(DefaultOutput::from(sink))));
            }
            ListResult::Error => {
                volumes.set(None);
                report(AudioReading::DefaultOutput(None));
            }
            ListResult::End => {}
        });
    drop(query);
}

impl From<&SinkInfo<'_>> for DefaultOutput {
    fn from(sink: &SinkInfo<'_>) -> Self {
        Self {
            sink: sink.name.as_deref().map(str::to_owned),
            description: sink.description.as_deref().map(str::to_owned),
            volume: Volume::of(sink.volume.avg().0, PulseVolume::NORMAL.0, sink.mute),
        }
    }
}
