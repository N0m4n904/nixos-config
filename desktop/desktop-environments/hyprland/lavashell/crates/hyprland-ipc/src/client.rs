// SPDX-License-Identifier: GPL-3.0-only
use crate::{RequestError, WindowAddress};
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Client {
    pub address: WindowAddress,
    pub class: String,
    pub title: String,
}

impl Client {
    pub(crate) fn list_from_json(json: &str) -> Result<Vec<Self>, RequestError> {
        serde_json::from_str(json).map_err(RequestError::Clients)
    }
}

#[cfg(test)]
mod tests;
