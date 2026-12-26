// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use super::WidgetReading;
use hyprland_ipc::{Client, Instance, Monitor, RequestError, Workspace};
use lavashell::errors::message_chain;
use lavashell::prelude::{Dp, MessageSender, Rect};
use std::collections::HashMap;

/// Where the visible windows lie on each monitor, measured from its top left.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WindowAreas(HashMap<String, Vec<Rect>>);

impl WindowAreas {
    pub fn cover(&self, output: &str, area: Rect) -> bool {
        (self.0.get(output)).is_some_and(|windows| {
            (windows.iter()).any(|window| window.intersection(area).is_some())
        })
    }

    fn of(monitors: &[Monitor], clients: &[Client]) -> Self {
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

#[derive(Clone)]
pub struct WindowReporter {
    instance: Instance,
    readings: MessageSender<WidgetReading>,
}

impl WindowReporter {
    pub fn new(instance: Instance, readings: MessageSender<WidgetReading>) -> Self {
        Self { instance, readings }
    }

    pub fn report(&self) {
        match self.read() {
            Ok(areas) => super::sources::send(&self.readings, WidgetReading::Windows(areas)),
            Err(failure) => log::warn!(
                "the windows over the widgets cannot be read: {}",
                message_chain(failure)
            ),
        }
    }

    fn read(&self) -> Result<WindowAreas, RequestError> {
        Ok(WindowAreas::of(
            &self.instance.monitors()?,
            &self.instance.clients()?,
        ))
    }
}
