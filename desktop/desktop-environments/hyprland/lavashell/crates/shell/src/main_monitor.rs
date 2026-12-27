// SPDX-License-Identifier: GPL-3.0-only
//! The windows of the monitor that carries the bar and the dock.
#[cfg(test)]
mod tests;

use crate::bar::BarReach;
use hyprland_desktop_visibility::VisibilityFile;
use hyprland_ipc::{
    Client, Fullscreen, Instance, MonitorDescription, NormalWorkspace, Placement, RequestError,
    WindowPlacement, Workspace,
};
use hyprland_widget_cover::{WindowAreas, clock_area};
use lavashell::prelude::Dp;

#[derive(Clone, Copy)]
pub struct MainMonitor<'a> {
    pub instance: &'a Instance,
    description: &'a MonitorDescription,
    visibility: &'a VisibilityFile,
}

pub struct MainMonitorWindows {
    pub clients: Vec<Client>,
    pub placements: Vec<WindowPlacement>,
    pub shown_workspace: Option<NormalWorkspace>,
    /// Whether a window lies over the clock on the wallpaper.
    pub clock_covered: bool,
    /// Whether the user hid the widgets on the wallpaper.
    pub widgets_hidden: bool,
}

impl<'a> MainMonitor<'a> {
    pub fn new(
        instance: &'a Instance,
        description: &'a MonitorDescription,
        visibility: &'a VisibilityFile,
    ) -> Self {
        Self {
            instance,
            description,
            visibility,
        }
    }

    pub fn windows(self) -> Result<MainMonitorWindows, RequestError> {
        let clients = self.instance.clients()?;
        let monitors = self.instance.monitors()?;
        let main = (monitors.iter()).find(|shown| self.description.matches(&shown.description));
        let clock_covered = main.is_some_and(|main| {
            let clock = clock_area(Dp::new(main.layout.logical_size().height));
            WindowAreas::of(&monitors, &clients).cover(&main.name, clock)
        });
        Ok(MainMonitorWindows {
            shown_workspace: main.map(|main| main.active_workspace.clone()),
            placements: self.instance.placements()?,
            clients,
            clock_covered,
            widgets_hidden: !self.visibility.read().widgets,
        })
    }
}

impl MainMonitorWindows {
    pub fn has_window_beneath_dock(&self) -> bool {
        self.shows_window(|placement| placement != Placement::Free)
    }

    pub fn bar_reach(&self) -> BarReach {
        if self.widgets_hidden || self.shows_window(|placement| placement == Placement::Maximized) {
            BarReach::Whole
        } else if self.clock_covered {
            BarReach::Clock
        } else {
            BarReach::RightPart
        }
    }

    fn shows_window(&self, is_placed: impl Fn(Placement) -> bool) -> bool {
        self.shown_clients().any(|client| {
            client.fullscreen == Fullscreen::On
                || (self.placements.iter())
                    .any(|window| window.address == client.address && is_placed(window.placement))
        })
    }

    fn shown_clients(&self) -> impl Iterator<Item = &Client> {
        self.clients.iter().filter(|client| {
            matches!(
                (&client.workspace, &self.shown_workspace),
                (Workspace::Normal(workspace), Some(shown)) if workspace.id == shown.id
            )
        })
    }
}
