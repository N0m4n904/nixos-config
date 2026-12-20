// SPDX-License-Identifier: GPL-3.0-only
use crate::{LayoutPosition, MonitorId, RequestError, WindowAddress, Workspace};
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Client {
    pub address: WindowAddress,
    pub class: String,
    pub title: String,
    pub workspace: Workspace,
    pub monitor: MonitorId,
    pub at: LayoutPosition,
    pub size: WindowSize,
    pub fullscreen: Fullscreen,
    #[serde(rename = "focusHistoryID")]
    pub focus_history: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(from = "u8")]
pub enum Fullscreen {
    Off,
    On,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(from = "[u32; 2]")]
pub struct WindowSize {
    pub width: u32,
    pub height: u32,
}

impl Client {
    pub(crate) fn list_from_json(json: &str) -> Result<Vec<Self>, RequestError> {
        serde_json::from_str(json).map_err(RequestError::Clients)
    }

    #[must_use]
    pub fn is_focused(&self) -> bool {
        self.focus_history == 0
    }
}

impl From<[u32; 2]> for WindowSize {
    fn from([width, height]: [u32; 2]) -> Self {
        Self { width, height }
    }
}

impl From<u8> for Fullscreen {
    fn from(mode: u8) -> Self {
        if mode == 0 { Self::Off } else { Self::On }
    }
}

#[cfg(test)]
mod tests;
