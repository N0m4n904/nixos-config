// SPDX-License-Identifier: GPL-3.0-only
use super::WidgetReading;
use hyprland_ipc::{Instance, RequestError};
use hyprland_widget_cover::WindowAreas;
use lavashell::errors::message_chain;
use lavashell::prelude::MessageSender;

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
