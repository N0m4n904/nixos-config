// SPDX-License-Identifier: GPL-3.0-only
use crate::{NormalWorkspace, RequestError, WindowSize};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct MonitorId(pub i64);

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Monitor {
    pub id: MonitorId,
    pub name: String,
    pub description: String,
    pub model: String,
    #[serde(flatten)]
    pub layout: MonitorLayout,
    #[serde(rename = "activeWorkspace")]
    pub active_workspace: NormalWorkspace,
    pub focused: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct MonitorLayout {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
    pub transform: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(from = "[i32; 2]")]
pub struct LayoutPosition {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutSize {
    pub width: f64,
    pub height: f64,
}

impl Monitor {
    pub(crate) fn list_from_json(json: &str) -> Result<Vec<Self>, RequestError> {
        serde_json::from_str(json).map_err(RequestError::Monitors)
    }

    #[must_use]
    pub fn display_name(&self) -> &str {
        if self.model.is_empty() {
            &self.name
        } else {
            &self.model
        }
    }
}

impl MonitorLayout {
    #[must_use]
    pub fn origin(&self) -> LayoutPosition {
        LayoutPosition {
            x: self.x,
            y: self.y,
        }
    }

    #[must_use]
    pub fn pixel_size(&self) -> WindowSize {
        if self.is_turned_sideways() {
            WindowSize {
                width: self.height,
                height: self.width,
            }
        } else {
            WindowSize {
                width: self.width,
                height: self.height,
            }
        }
    }

    #[must_use]
    pub fn logical_size(&self) -> LayoutSize {
        let pixels = self.pixel_size();
        LayoutSize {
            width: f64::from(pixels.width) / self.scale,
            height: f64::from(pixels.height) / self.scale,
        }
    }

    // Transforms 1, 3, 5 and 7 turn the output by 90 or 270 degrees, flipped or not
    // (wl_output.transform, https://wayland.app/protocols/wayland#wl_output:enum:transform,
    // checked 2026-12-20).
    fn is_turned_sideways(&self) -> bool {
        self.transform % 2 == 1
    }
}

impl From<[i32; 2]> for LayoutPosition {
    fn from([x, y]: [i32; 2]) -> Self {
        Self { x, y }
    }
}

#[cfg(test)]
mod tests;
