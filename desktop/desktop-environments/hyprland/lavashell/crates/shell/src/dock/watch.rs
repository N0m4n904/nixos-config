// SPDX-License-Identifier: GPL-3.0-only
use super::arrangement::{Arrangement, Desktop, DockTile};
use crate::settings::MonitorDescription;
use crate::sources::{Reading, pictures};
use hyprland_ipc::{Events, Instance, RequestError, SpecialWorkspace, WindowEvent};
use hyprland_shell_data::apps::{App, AppCatalog, DesktopId};
use lavashell::errors::message_chain;
use lavashell::prelude::{Image, MessageError, MessageSender};
use std::collections::HashMap;
use std::convert::Infallible;

#[derive(Clone)]
pub struct ShownDock {
    pub tiles: Vec<ShownTile>,
    pub fullscreen_shown: bool,
}

#[derive(Clone)]
pub struct ShownTile {
    pub tile: DockTile,
    pub icon: Option<Image>,
}

pub struct DockSources<'a> {
    pub instance: &'a Instance,
    pub catalog: &'a AppCatalog,
    pub pinned: &'a [App],
    pub minimized: &'a SpecialWorkspace,
    pub monitor: &'a MonitorDescription,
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

pub fn follow(sources: &DockSources<'_>, events: Events, readings: &MessageSender<Reading>) {
    let mut icons = IconCache::default();
    let Err(stop) = report_changes(sources, events, readings, &mut icons);
    match stop {
        WatchStop::Lost(lost) => {
            if let Err(refusal) = readings.send(Reading::HyprlandLost(lost)) {
                log::debug!("the shell ended before Hyprland was lost: {refusal}");
            }
        }
        WatchStop::ShellEnded(refusal) => log::debug!("{refusal}"),
    }
}

fn report_changes(
    sources: &DockSources<'_>,
    events: Events,
    readings: &MessageSender<Reading>,
    icons: &mut IconCache,
) -> Result<Infallible, WatchStop> {
    let mut report = || -> Result<(), WatchStop> {
        let dock = sources.shown_dock(icons)?;
        Ok(readings.send(Reading::Dock(dock))?)
    };
    report()?;
    for event in events {
        match event? {
            Ok(
                WindowEvent::Opened(_)
                | WindowEvent::Closed(_)
                | WindowEvent::Moved(_)
                | WindowEvent::Focused
                | WindowEvent::FullscreenChanged
                | WindowEvent::WorkspaceShown,
            ) => report()?,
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

impl DockSources<'_> {
    fn shown_dock(&self, icons: &mut IconCache) -> Result<ShownDock, RequestError> {
        let clients = self.instance.clients()?;
        let monitors = self.instance.monitors()?;
        let shown_workspace = (monitors.iter())
            .find(|monitor| self.monitor.matches(&monitor.description))
            .map(|monitor| &monitor.active_workspace);
        let desktop = Desktop {
            clients: &clients,
            shown_workspace,
            minimized: self.minimized,
        };
        let arrangement = Arrangement::of(self.pinned, &desktop, |class| {
            self.catalog.app_of_window(class)
        });
        let tiles = (arrangement.tiles.into_iter())
            .map(|tile| ShownTile {
                icon: icons.image_of(&tile.app),
                tile,
            })
            .collect();
        Ok(ShownDock {
            tiles,
            fullscreen_shown: arrangement.fullscreen_shown,
        })
    }
}

#[derive(Default)]
struct IconCache(HashMap<DesktopId, Option<Image>>);

impl IconCache {
    fn image_of(&mut self, app: &App) -> Option<Image> {
        (self.0.entry(app.id.clone()))
            .or_insert_with(|| app.icon.as_ref().and_then(pictures::app_icon))
            .clone()
    }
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
