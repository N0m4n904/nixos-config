// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::Context;
use libpulse_binding::context::introspect::{SinkInfo, SinkInputInfo};
use libpulse_binding::proplist::properties::APPLICATION_NAME;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutputId(pub(super) u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AppId(pub(super) u32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub id: OutputId,
    pub name: Option<String>,
    pub default: bool,
    pub apps: Vec<App>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub id: AppId,
    pub name: Option<String>,
    pub muted: bool,
}

pub(super) struct SinkReading {
    pub id: OutputId,
    pub name: Option<String>,
    pub description: Option<String>,
}

pub(super) struct SinkInputReading {
    pub app: App,
    pub sink: OutputId,
}

pub(super) fn arrange(
    default_sink: Option<&str>,
    mut sinks: Vec<SinkReading>,
    mut inputs: Vec<SinkInputReading>,
) -> Vec<Output> {
    sinks.sort_by_key(|sink| sink.id);
    inputs.sort_by_key(|input| input.app.id);
    sinks
        .into_iter()
        .map(|sink| Output {
            id: sink.id,
            default: sink.name.is_some() && sink.name.as_deref() == default_sink,
            apps: (inputs.iter())
                .filter(|input| input.sink == sink.id)
                .map(|input| input.app.clone())
                .collect(),
            name: sink.description.or(sink.name),
        })
        .collect()
}

struct ServerReading {
    default_sink: Option<String>,
}

#[derive(Default)]
struct Snapshot {
    server: Option<ServerReading>,
    sinks: Option<Vec<SinkReading>>,
    inputs: Option<Vec<SinkInputReading>>,
}

impl Snapshot {
    fn take_complete(&mut self) -> Option<Vec<Output>> {
        match (self.server.take(), self.sinks.take(), self.inputs.take()) {
            (Some(server), Some(sinks), Some(inputs)) => {
                Some(arrange(server.default_sink.as_deref(), sinks, inputs))
            }
            (server, sinks, inputs) => {
                *self = Self {
                    server,
                    sinks,
                    inputs,
                };
                None
            }
        }
    }
}

pub(super) fn read(context: &Context, report: &Rc<impl Fn(Option<Vec<Output>>) + 'static>) {
    let snapshot = Rc::new(RefCell::new(Snapshot::default()));
    let introspector = context.introspect();
    let finish = {
        let (snapshot, report) = (Rc::clone(&snapshot), Rc::clone(report));
        Rc::new(move || {
            if let Some(outputs) = snapshot.borrow_mut().take_complete() {
                report(Some(outputs));
            }
        })
    };
    let server = {
        let (snapshot, finish) = (Rc::clone(&snapshot), Rc::clone(&finish));
        introspector.get_server_info(move |server| {
            let default_sink = server.default_sink_name.as_deref().map(str::to_owned);
            snapshot.borrow_mut().server = Some(ServerReading { default_sink });
            finish();
        })
    };
    drop(server);
    let mut sinks = Vec::new();
    let sink_list = {
        let (snapshot, finish, report) =
            (Rc::clone(&snapshot), Rc::clone(&finish), Rc::clone(report));
        introspector.get_sink_info_list(move |result| match result {
            ListResult::Item(sink) => sinks.push(SinkReading::from(sink)),
            ListResult::End => {
                snapshot.borrow_mut().sinks = Some(std::mem::take(&mut sinks));
                finish();
            }
            ListResult::Error => report(None),
        })
    };
    drop(sink_list);
    let mut inputs = Vec::new();
    let input_list = {
        let (snapshot, finish, report) =
            (Rc::clone(&snapshot), Rc::clone(&finish), Rc::clone(report));
        introspector.get_sink_input_info_list(move |result| match result {
            ListResult::Item(input) => inputs.push(SinkInputReading::from(input)),
            ListResult::End => {
                snapshot.borrow_mut().inputs = Some(std::mem::take(&mut inputs));
                finish();
            }
            ListResult::Error => report(None),
        })
    };
    drop(input_list);
}

impl From<&SinkInfo<'_>> for SinkReading {
    fn from(sink: &SinkInfo<'_>) -> Self {
        Self {
            id: OutputId(sink.index),
            name: sink.name.as_deref().map(str::to_owned),
            description: sink.description.as_deref().map(str::to_owned),
        }
    }
}

impl From<&SinkInputInfo<'_>> for SinkInputReading {
    fn from(input: &SinkInputInfo<'_>) -> Self {
        let name = (input.proplist.get_str(APPLICATION_NAME))
            .or_else(|| input.name.as_deref().map(str::to_owned));
        Self {
            app: App {
                id: AppId(input.index),
                name,
                muted: input.mute,
            },
            sink: OutputId(input.sink),
        }
    }
}
