// SPDX-License-Identifier: GPL-3.0-only
use hyprland_ipc::{
    BarOpening, Client, Events, FrameMode, Instance, RequestError, WindowAddress, WindowEvent,
    WindowFrameMode,
};
use lavashell::errors::message_chain;
use lavashell::prelude::{MessageError, MessageSender};
use std::convert::Infallible;

pub enum HyprlandReport {
    Listed {
        clients: Vec<Client>,
        modes: Vec<WindowFrameMode>,
    },
    Retitled {
        address: WindowAddress,
        title: String,
    },
    Reframed {
        address: WindowAddress,
        mode: FrameMode,
    },
    BarOpening {
        address: WindowAddress,
        opening: BarOpening,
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
        let clients = instance.clients()?;
        let modes = instance.frame_modes()?;
        Ok(reports.send(HyprlandReport::Listed { clients, modes })?)
    };
    report_list()?;
    for event in events {
        match event? {
            Ok(WindowEvent::Opened(_) | WindowEvent::Closed(_)) => report_list()?,
            Ok(WindowEvent::Retitled { address, title }) => {
                reports.send(HyprlandReport::Retitled { address, title })?;
            }
            Ok(WindowEvent::Reframed { address, mode }) => {
                reports.send(HyprlandReport::Reframed { address, mode })?;
            }
            Ok(WindowEvent::BarOpening { address, opening }) => {
                reports.send(HyprlandReport::BarOpening { address, opening })?;
            }
            Ok(
                WindowEvent::Placed { .. }
                | WindowEvent::Moved(_)
                | WindowEvent::Focused
                | WindowEvent::MonitorFocused(_)
                | WindowEvent::MonitorsChanged
                | WindowEvent::FullscreenChanged
                | WindowEvent::WorkspaceShown
                | WindowEvent::OverviewToggled
                | WindowEvent::WallpaperChanged
                | WindowEvent::DesktopVisibilityChanged
                | WindowEvent::VolumeKeyPressed(_),
            ) => {}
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
