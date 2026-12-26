// SPDX-License-Identifier: GPL-3.0-only
//! Which windows lie over the widgets on the wallpaper.
#![forbid(unsafe_code)]
#[cfg(test)]
mod tests;

use hyprland_ipc::{Client, Monitor, Workspace};
use lavashell::prelude::{Dp, Rect};
use std::collections::HashMap;

/// How far the widgets stand from the left edge of a monitor.
pub const LEFT: Dp = Dp::new(64.0);
const CLOCK_TOP: Dp = Dp::new(452.0);
const CLOCK_BOTTOM: Dp = Dp::new(200.0);
const CLOCK_WIDTH: Dp = Dp::new(560.0);

/// Where the clock stands on a monitor of this height.
#[must_use]
pub fn clock_area(monitor_height: Dp) -> Rect {
    Rect {
        x: LEFT,
        y: monitor_height - CLOCK_TOP,
        width: CLOCK_WIDTH,
        height: CLOCK_TOP - CLOCK_BOTTOM,
    }
}

/// Where the visible windows lie on each monitor, measured from its top left.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WindowAreas(HashMap<String, Vec<Rect>>);

impl WindowAreas {
    #[must_use]
    pub fn cover(&self, output: &str, area: Rect) -> bool {
        (self.0.get(output)).is_some_and(|windows| {
            (windows.iter()).any(|window| window.intersection(area).is_some())
        })
    }

    #[must_use]
    pub fn of(monitors: &[Monitor], clients: &[Client]) -> Self {
        let is_visible = |client: &&Client| {
            monitors.iter().any(|monitor| {
                matches!(&client.workspace, Workspace::Normal(workspace)
                    if workspace.id == monitor.active_workspace.id)
            })
        };
        let visible: Vec<_> = clients.iter().filter(is_visible).collect();
        let areas = monitors.iter().map(|monitor| {
            let windows = visible.iter().map(|client| area_on(monitor, client));
            (monitor.name.clone(), windows.collect())
        });
        Self(areas.collect())
    }
}

fn area_on(monitor: &Monitor, client: &Client) -> Rect {
    let origin = monitor.layout.origin();
    let along = |place: i32, origin: i32| Dp::new(f64::from(place) - f64::from(origin));
    Rect {
        x: along(client.at.x, origin.x),
        y: along(client.at.y, origin.y),
        width: Dp::new(client.size.width.into()),
        height: Dp::new(client.size.height.into()),
    }
}
