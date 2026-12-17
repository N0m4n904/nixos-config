// SPDX-License-Identifier: GPL-3.0-only
use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::subscribe::InterestMaskSet;
use libpulse_binding::context::{Context, FlagSet, State};
use libpulse_binding::error::PAErr;
use libpulse_binding::mainloop::threaded::Mainloop;
use libpulse_binding::volume::Volume as PulseVolume;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::Receiver;

const CLIENT_NAME: &str = "hyprland-shell";
// The pulse protocol resolves this name to whatever output is the default right now.
// https://www.freedesktop.org/wiki/Software/PulseAudio/Documentation/User/CLI/ (checked 2026-12-17)
const DEFAULT_OUTPUT: &str = "@DEFAULT_SINK@";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volume {
    level: u32,
    pub muted: bool,
}

impl Volume {
    #[must_use]
    pub fn percent(self) -> f64 {
        f64::from(self.level) * 100.0 / f64::from(PulseVolume::NORMAL.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioCommand {
    ToggleMute,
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
    report: impl Fn(Option<Volume>) + 'static,
) -> Result<(), AudioError> {
    let mut mainloop = Mainloop::new().ok_or(AudioError::CreateMainloop)?;
    let context = Rc::new(RefCell::new(
        Context::new(&mainloop, CLIENT_NAME).ok_or(AudioError::CreateContext)?,
    ));
    let muted = Rc::new(Cell::new(None));
    let report = Rc::new(report);
    watch_default_output(&context, &muted, &report);
    context
        .borrow_mut()
        .connect(None, FlagSet::NOFAIL, None)
        .map_err(AudioError::Connect)?;
    mainloop.start().map_err(AudioError::StartMainloop)?;
    for command in commands {
        mainloop.lock();
        match command {
            AudioCommand::ToggleMute => {
                if let Some(muted) = muted.get() {
                    let toggle = context.borrow().introspect().set_sink_mute_by_name(
                        DEFAULT_OUTPUT,
                        !muted,
                        None,
                    );
                    drop(toggle);
                }
            }
        }
        mainloop.unlock();
    }
    mainloop.stop();
    Ok(())
}

fn watch_default_output(
    context: &Rc<RefCell<Context>>,
    muted: &Rc<Cell<Option<bool>>>,
    report: &Rc<impl Fn(Option<Volume>) + 'static>,
) {
    let read = {
        let (context, muted, report) = (Rc::clone(context), Rc::clone(muted), Rc::clone(report));
        move || read_default_output(&context, &muted, &report)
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
                    let subscription =
                        context.subscribe(InterestMaskSet::SINK | InterestMaskSet::SERVER, |_| {});
                    drop(subscription);
                    drop(context);
                    read();
                }
                State::Failed | State::Terminated => {
                    log::warn!("the connection to PipeWire's PulseAudio server ended");
                    lost(None);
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
    muted: &Rc<Cell<Option<bool>>>,
    report: &Rc<impl Fn(Option<Volume>) + 'static>,
) {
    let Ok(context) = context.try_borrow() else {
        return;
    };
    let (muted, report) = (Rc::clone(muted), Rc::clone(report));
    let query = context
        .introspect()
        .get_sink_info_by_name(DEFAULT_OUTPUT, move |result| match result {
            ListResult::Item(sink) => {
                muted.set(Some(sink.mute));
                report(Some(Volume {
                    level: sink.volume.avg().0,
                    muted: sink.mute,
                }));
            }
            ListResult::Error => {
                muted.set(None);
                report(None);
            }
            ListResult::End => {}
        });
    drop(query);
}
