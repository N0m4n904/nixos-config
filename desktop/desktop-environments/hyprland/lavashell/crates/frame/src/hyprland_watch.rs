// SPDX-License-Identifier: GPL-3.0-only
use hyprland_ipc::{Client, Events, Instance, RequestError, WindowAddress, WindowEvent};
use lavashell::errors::message_chain;
use lavashell::prelude::{MessageError, MessageSender};
use std::convert::Infallible;

pub enum HyprlandReport {
    Listed(Vec<Client>),
    Retitled {
        address: WindowAddress,
        title: String,
    },
    Lost(HyprlandLost),
}

#[derive(Debug, thiserror::Error)]
pub enum HyprlandLost {
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("Hyprland ended its event stream")]
    EventsEnded,
}

pub fn follow(instance: &Instance, events: Events, reports: &MessageSender<HyprlandReport>) {
    let Err(stop) = report_changes(instance, events, reports);
    match stop {
        FollowStop::Lost(lost) => {
            if let Err(refusal) = reports.send(HyprlandReport::Lost(lost)) {
                log::debug!("the frames ended before Hyprland was lost: {refusal}");
            }
        }
        FollowStop::FramesEnded(refusal) => log::debug!("{refusal}"),
    }
}

fn report_changes(
    instance: &Instance,
    events: Events,
    reports: &MessageSender<HyprlandReport>,
) -> Result<Infallible, FollowStop> {
    let report_list = || -> Result<(), FollowStop> {
        Ok(reports.send(HyprlandReport::Listed(instance.clients()?))?)
    };
    report_list()?;
    for event in events {
        match event? {
            Ok(WindowEvent::Opened(_) | WindowEvent::Closed(_)) => report_list()?,
            Ok(WindowEvent::Retitled { address, title }) => {
                reports.send(HyprlandReport::Retitled { address, title })?;
            }
            Err(refusal) => log::warn!("{}", message_chain(refusal)),
        }
    }
    Err(HyprlandLost::EventsEnded.into())
}

enum FollowStop {
    Lost(HyprlandLost),
    FramesEnded(MessageError),
}

impl From<HyprlandLost> for FollowStop {
    fn from(lost: HyprlandLost) -> Self {
        Self::Lost(lost)
    }
}

impl From<RequestError> for FollowStop {
    fn from(error: RequestError) -> Self {
        Self::Lost(error.into())
    }
}

impl From<MessageError> for FollowStop {
    fn from(refusal: MessageError) -> Self {
        Self::FramesEnded(refusal)
    }
}
