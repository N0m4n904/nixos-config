// SPDX-License-Identifier: GPL-3.0-only
mod outputs;

pub use outputs::{App, AppId, Output, OutputId};

use crate::quantity::Fraction;
use crate::volume::Volume;
use async_channel::{Receiver, Sender};
use async_io::Timer;
use futures_lite::future;
use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::introspect::SinkInfo;
use libpulse_binding::context::subscribe::InterestMaskSet;
use libpulse_binding::context::{Context, FlagSet, State};
use libpulse_binding::error::PAErr;
use libpulse_binding::mainloop::threaded::Mainloop;
use libpulse_binding::volume::{ChannelVolumes, Volume as PulseVolume};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

const CLIENT_NAME: &str = "hyprland-shell";
// The pulse protocol resolves this name to whatever output is the default right now.
// https://www.freedesktop.org/wiki/Software/PulseAudio/Documentation/User/CLI/ (checked 2026-12-17)
const DEFAULT_OUTPUT: &str = "@DEFAULT_SINK@";
// Keeps a server that ends every connection from being connected to without a break.
const CONNECTION_PAUSE: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioCommand {
    SetMuted(bool),
    SetVolume(Fraction),
    SetDefaultOutput(OutputId),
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

pub async fn follow(
    commands: &Receiver<AudioCommand>,
    report: impl Fn(AudioReading) + 'static,
) -> Result<(), AudioError> {
    let report = Rc::new(report);
    loop {
        let (ended, connection_ended) = async_channel::bounded(1);
        match Connection::open(&report, ended) {
            Ok(mut connection) => {
                let commanded = async {
                    while let Ok(command) = commands.recv().await {
                        connection.obey(command);
                    }
                    Followed::UntilUnneeded
                };
                let lost = async {
                    if let Err(closed) = connection_ended.recv().await {
                        log::debug!("the connection to PipeWire is gone: {closed}");
                    }
                    Followed::UntilLost
                };
                if let Followed::UntilUnneeded = future::or(commanded, lost).await {
                    return Ok(());
                }
            }
            Err(AudioError::Connect(failure)) => {
                log::debug!("PipeWire's PulseAudio server cannot be reached: {failure}");
            }
            Err(failure) => return Err(failure),
        }
        let paused_until = Timer::after(CONNECTION_PAUSE).await;
        log::trace!("PipeWire is connected to again at {paused_until:?}");
    }
}

enum Followed {
    UntilLost,
    UntilUnneeded,
}

struct Connection {
    context: Rc<RefCell<Context>>,
    volumes: Rc<Cell<Option<ChannelVolumes>>>,
    mainloop: Mainloop,
}

impl Connection {
    fn open(
        report: &Rc<impl Fn(AudioReading) + 'static>,
        ended: Sender<()>,
    ) -> Result<Self, AudioError> {
        let mainloop = Mainloop::new().ok_or(AudioError::CreateMainloop)?;
        let context = Context::new(&mainloop, CLIENT_NAME).ok_or(AudioError::CreateContext)?;
        let mut connection = Self {
            context: Rc::new(RefCell::new(context)),
            volumes: Rc::new(Cell::new(None)),
            mainloop,
        };
        watch(&connection.context, &connection.volumes, report, ended);
        (connection.context.borrow_mut())
            .connect(None, FlagSet::NOAUTOSPAWN, None)
            .map_err(AudioError::Connect)?;
        (connection.mainloop.start()).map_err(AudioError::StartMainloop)?;
        Ok(connection)
    }

    fn obey(&mut self, command: AudioCommand) {
        self.mainloop.lock();
        let state = self.context.borrow().get_state();
        if state == State::Ready {
            obey(&self.context, self.volumes.get(), command);
        } else {
            log::warn!("{command:?} is dropped, as PipeWire is not connected");
        }
        self.mainloop.unlock();
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.mainloop.lock();
        let mut context = self.context.borrow_mut();
        context.set_state_callback(None);
        context.set_subscribe_callback(None);
        context.disconnect();
        drop(context);
        self.mainloop.unlock();
        self.mainloop.stop();
    }
}

fn obey(context: &Rc<RefCell<Context>>, volumes: Option<ChannelVolumes>, command: AudioCommand) {
    let mut introspector = context.borrow().introspect();
    match (command, volumes) {
        (AudioCommand::MoveApp { app, output }, _) => {
            let move_app = introspector.move_sink_input_by_index(app.0, output.0, None);
            drop(move_app);
        }
        (AudioCommand::SetDefaultOutput(output), _) => set_default_output(context, output),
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

fn set_default_output(context: &Rc<RefCell<Context>>, output: OutputId) {
    let introspector = context.borrow().introspect();
    let context = Rc::clone(context);
    let query = introspector.get_sink_info_by_index(output.0, move |result| match result {
        ListResult::Item(sink) => {
            let (Some(name), Ok(mut context)) = (&sink.name, context.try_borrow_mut()) else {
                log::warn!("{output:?} cannot become the default output");
                return;
            };
            let change = context.set_default_sink(name, move |accepted| {
                if !accepted {
                    log::warn!("PipeWire refused {output:?} as the default output");
                }
            });
            drop(change);
        }
        ListResult::Error => log::warn!("{output:?} is gone and cannot become the default output"),
        ListResult::End => {}
    });
    drop(query);
}

fn watch(
    context: &Rc<RefCell<Context>>,
    volumes: &Rc<Cell<Option<ChannelVolumes>>>,
    report: &Rc<impl Fn(AudioReading) + 'static>,
    ended: Sender<()>,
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
                    if let Err(refusal) = ended.try_send(()) {
                        log::debug!("the connection is already given up: {refusal}");
                    }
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
