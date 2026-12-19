// SPDX-License-Identifier: GPL-3.0-only
use crate::dock::shown::{DockSources, IconCache};
use crate::overview::OverviewToggled;
use crate::sources::Reading;
use hyprland_ipc::{Events, RequestError, WindowEvent};
use lavashell::errors::message_chain;
use lavashell::prelude::{MessageError, MessageSender};
use std::convert::Infallible;

pub struct FocusMoved;

pub struct WatchReports<'a> {
    pub readings: &'a MessageSender<Reading>,
    pub focus_moved: &'a MessageSender<FocusMoved>,
    pub overview_toggled: &'a MessageSender<OverviewToggled>,
}

#[derive(Debug, thiserror::Error)]
pub enum HyprlandLost {
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("Hyprland ended its event stream")]
    EventsEnded,
}

enum WatchStop {
    Lost(HyprlandLost),
    ShellEnded(MessageError),
}

pub fn follow(dock: &DockSources<'_>, events: Events, reports: &WatchReports<'_>) {
    let Err(stop) = report_changes(dock, events, reports);
    match stop {
        WatchStop::Lost(lost) => {
            if let Err(refusal) = reports.readings.send(Reading::HyprlandLost(lost)) {
                log::debug!("the shell ended before Hyprland was lost: {refusal}");
            }
        }
        WatchStop::ShellEnded(refusal) => log::debug!("{refusal}"),
    }
}

fn report_changes(
    dock: &DockSources<'_>,
    events: Events,
    reports: &WatchReports<'_>,
) -> Result<Infallible, WatchStop> {
    let mut icons = IconCache::default();
    let mut report_dock = || -> Result<(), WatchStop> {
        let shown = dock.shown_dock(&mut icons)?;
        Ok(reports.readings.send(Reading::Dock(shown))?)
    };
    report_dock()?;
    let focused = dock
        .instance
        .monitors()?
        .into_iter()
        .find(|monitor| monitor.focused);
    if let Some(monitor) = focused {
        reports
            .readings
            .send(Reading::FocusedMonitor(monitor.name))?;
    }
    for event in events {
        match event? {
            Ok(WindowEvent::Focused) => {
                report_dock()?;
                reports.focus_moved.send(FocusMoved)?;
            }
            Ok(WindowEvent::OverviewToggled) => reports.overview_toggled.send(OverviewToggled)?,
            Ok(WindowEvent::MonitorFocused(name)) => {
                reports.readings.send(Reading::FocusedMonitor(name))?;
            }
            Ok(
                WindowEvent::Opened(_)
                | WindowEvent::Closed(_)
                | WindowEvent::Moved(_)
                | WindowEvent::FullscreenChanged
                | WindowEvent::WorkspaceShown,
            ) => report_dock()?,
            Ok(
                WindowEvent::Retitled { .. }
                | WindowEvent::Reframed { .. }
                | WindowEvent::BarOpening { .. },
            ) => {}
            Err(refusal) => log::warn!("{}", message_chain(refusal)),
        }
    }
    Err(HyprlandLost::EventsEnded.into())
}

impl From<HyprlandLost> for WatchStop {
    fn from(lost: HyprlandLost) -> Self {
        Self::Lost(lost)
    }
}

impl From<RequestError> for WatchStop {
    fn from(error: RequestError) -> Self {
        Self::Lost(error.into())
    }
}

impl From<MessageError> for WatchStop {
    fn from(refusal: MessageError) -> Self {
        Self::ShellEnded(refusal)
    }
}
