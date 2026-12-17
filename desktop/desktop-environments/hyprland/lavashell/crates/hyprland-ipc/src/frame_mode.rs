// SPDX-License-Identifier: GPL-3.0-only
use crate::{FrameModeRefusal, RequestError, WindowAddress};
use serde::{Deserialize, Deserializer};
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameMode {
    Lens,
    Grip,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct WindowFrameMode {
    pub address: WindowAddress,
    pub mode: FrameMode,
}

impl WindowFrameMode {
    pub(crate) fn list_from_json(json: &str) -> Result<Vec<Self>, RequestError> {
        serde_json::from_str(json).map_err(RequestError::FrameModes)
    }
}

impl FromStr for FrameMode {
    type Err = FrameModeRefusal;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "lens" => Ok(Self::Lens),
            "grip" => Ok(Self::Grip),
            "none" => Ok(Self::None),
            _ => Err(FrameModeRefusal(text.to_owned())),
        }
    }
}

impl<'de> Deserialize<'de> for FrameMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests;
