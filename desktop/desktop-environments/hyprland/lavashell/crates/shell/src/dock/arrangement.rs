// SPDX-License-Identifier: GPL-3.0-only
use crate::window_commands::WindowCommand;
use hyprland_ipc::{
    Client, Fullscreen, NormalWorkspace, SpecialWorkspace, WindowAddress, Workspace,
};
use hyprland_shell_data::apps::App;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DockWindow {
    pub address: WindowAddress,
    pub minimized: bool,
    pub focused: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DockTile {
    pub app: App,
    pub windows: Vec<DockWindow>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunningMark {
    None,
    Dot,
    WideDot,
    HollowDot,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arrangement {
    pub tiles: Vec<DockTile>,
    pub fullscreen_shown: bool,
}

pub struct Desktop<'a> {
    pub clients: &'a [Client],
    pub shown_workspace: Option<&'a NormalWorkspace>,
    pub minimized: &'a SpecialWorkspace,
}

impl Arrangement {
    pub fn of(
        pinned: &[App],
        desktop: &Desktop<'_>,
        app_of_window: impl Fn(&str) -> Option<App>,
    ) -> Self {
        let mut tiles: Vec<DockTile> = (pinned.iter())
            .map(|app| DockTile {
                app: app.clone(),
                windows: Vec::new(),
            })
            .collect();
        for client in desktop.clients {
            let Some(app) = app_of_window(&client.class) else {
                continue;
            };
            let window = DockWindow {
                address: client.address,
                minimized: desktop.minimized.is(&client.workspace),
                focused: client.is_focused(),
            };
            match tiles.iter_mut().find(|tile| tile.app.id == app.id) {
                Some(tile) => tile.windows.push(window),
                None => tiles.push(DockTile {
                    app,
                    windows: vec![window],
                }),
            }
        }
        Self {
            tiles,
            fullscreen_shown: desktop.shows_fullscreen(),
        }
    }
}

impl Desktop<'_> {
    fn shows_fullscreen(&self) -> bool {
        self.shown_workspace.is_some_and(|shown| {
            (self.clients.iter()).any(|client| {
                client.fullscreen == Fullscreen::On
                    && matches!(&client.workspace, Workspace::Normal(workspace) if workspace.id == shown.id)
            })
        })
    }
}

impl DockTile {
    pub fn running_mark(&self) -> RunningMark {
        match self.windows.as_slice() {
            [] => RunningMark::None,
            windows if windows.iter().all(|window| window.minimized) => RunningMark::HollowDot,
            [_] => RunningMark::Dot,
            _ => RunningMark::WideDot,
        }
    }

    pub fn command_on_press(&self) -> WindowCommand {
        let after_focused = (self.windows.iter())
            .position(|window| window.focused)
            .map_or(0, |focused| focused + 1);
        let next = self.windows.iter().cycle().nth(after_focused);
        match next {
            None => WindowCommand::Launch(self.app.id.clone()),
            Some(window) if window.minimized => WindowCommand::BringBack(window.address),
            Some(window) => WindowCommand::Focus(window.address),
        }
    }
}

#[cfg(test)]
mod tests;
