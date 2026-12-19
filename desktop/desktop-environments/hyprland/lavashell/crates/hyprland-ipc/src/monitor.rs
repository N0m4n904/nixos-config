// SPDX-License-Identifier: GPL-3.0-only
use crate::{NormalWorkspace, RequestError};
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Monitor {
    pub name: String,
    pub description: String,
    #[serde(rename = "activeWorkspace")]
    pub active_workspace: NormalWorkspace,
    pub focused: bool,
}

impl Monitor {
    pub(crate) fn list_from_json(json: &str) -> Result<Vec<Self>, RequestError> {
        serde_json::from_str(json).map_err(RequestError::Monitors)
    }
}

#[cfg(test)]
mod tests;
