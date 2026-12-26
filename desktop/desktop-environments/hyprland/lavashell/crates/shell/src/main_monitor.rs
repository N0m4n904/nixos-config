// SPDX-License-Identifier: GPL-3.0-only
//! The windows of the monitor that carries the bar and the dock.
#[cfg(test)]
mod tests;

use hyprland_ipc::{
    Client, Fullscreen, Instance, MonitorDescription, NormalWorkspace, Placement, RequestError,
    WindowPlacement, Workspace,
};

pub struct MainMonitorWindows {
    pub clients: Vec<Client>,
    pub placements: Vec<WindowPlacement>,
    pub shown_workspace: Option<NormalWorkspace>,
}

impl MainMonitorWindows {
    pub fn read(instance: &Instance, monitor: &MonitorDescription) -> Result<Self, RequestError> {
        Ok(Self {
            clients: instance.clients()?,
            placements: instance.placements()?,
            shown_workspace: (instance.monitors()?.into_iter())
                .find(|shown| monitor.matches(&shown.description))
                .map(|shown| shown.active_workspace),
        })
    }

    pub fn has_window_beneath_dock(&self) -> bool {
        self.shows_window(|placement| placement != Placement::Free)
    }

    pub fn has_maximized_window(&self) -> bool {
        self.shows_window(|placement| placement == Placement::Maximized)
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
