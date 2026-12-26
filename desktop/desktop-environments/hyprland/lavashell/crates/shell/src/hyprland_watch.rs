// SPDX-License-Identifier: GPL-3.0-only
use crate::dock::shown::{DockSources, IconCache};
use crate::main_monitor::MainMonitorWindows;
use crate::overview::OverviewToggled;
use crate::sources::Reading;
use crate::sources::overview::OverviewRequest;
use hyprland_ipc::{Events, RequestError, WindowEvent};
use lavashell::errors::message_chain;
use lavashell::prelude::{MessageError, MessageSender};
use std::convert::Infallible;
use std::sync::mpsc::{self, SendError};

pub struct FocusMoved;

pub struct WatchReports<'a> {
    pub readings: &'a MessageSender<Reading>,
    pub focus_moved: &'a MessageSender<FocusMoved>,
    pub overview_toggled: &'a MessageSender<OverviewToggled>,
    pub overview_requests: &'a mpsc::Sender<OverviewRequest>,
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
    OverviewEnded(SendError<OverviewRequest>),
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
        WatchStop::OverviewEnded(refusal) => log::debug!("the overview stopped reading: {refusal}"),
    }
}

fn report_changes(
    dock: &DockSources<'_>,
    events: Events,
    reports: &WatchReports<'_>,
) -> Result<Infallible, WatchStop> {
    let mut icons = IconCache::default();
    let mut report_windows = || -> Result<(), WatchStop> {
        let windows = MainMonitorWindows::read(dock.instance, dock.monitor)?;
        let maximized = windows.has_maximized_window();
        (reports.readings).send(Reading::WindowMaximized(maximized))?;
        let shown = dock.shown_dock(&windows, &mut icons);
        Ok(reports.readings.send(Reading::Dock(shown))?)
    };
    report_windows()?;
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
                report_windows()?;
                reports.focus_moved.send(FocusMoved)?;
            }
            Ok(WindowEvent::OverviewToggled) => reports.overview_toggled.send(OverviewToggled)?,
            Ok(WindowEvent::MonitorFocused(name)) => {
                reports.readings.send(Reading::FocusedMonitor(name))?;
            }
            Ok(WindowEvent::MonitorsChanged) => {
                (reports.overview_requests).send(OverviewRequest::MonitorsChanged)?;
            }
            Ok(WindowEvent::WallpaperChanged) => {
                (reports.overview_requests).send(OverviewRequest::WallpaperChanged)?;
            }
            Ok(WindowEvent::Opened(_) | WindowEvent::Closed(_)) => {
                report_windows()?;
                (reports.overview_requests).send(OverviewRequest::WindowsChanged)?;
            }
            Ok(
                WindowEvent::Moved(_)
                | WindowEvent::FullscreenChanged
                | WindowEvent::Placed { .. }
                | WindowEvent::WorkspaceShown,
            ) => report_windows()?,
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

impl From<SendError<OverviewRequest>> for WatchStop {
    fn from(refusal: SendError<OverviewRequest>) -> Self {
        Self::OverviewEnded(refusal)
    }
}

impl From<MessageError> for WatchStop {
    fn from(refusal: MessageError) -> Self {
        Self::ShellEnded(refusal)
    }
}
