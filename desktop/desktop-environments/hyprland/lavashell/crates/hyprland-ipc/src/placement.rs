// SPDX-License-Identifier: GPL-3.0-only
use crate::{PlacementRefusal, RequestError, WindowAddress};
use serde::{Deserialize, Deserializer};
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    Free,
    Maximized,
    SnappedLeft,
    SnappedRight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct WindowPlacement {
    pub address: WindowAddress,
    pub placement: Placement,
}

impl WindowPlacement {
    pub(crate) fn list_from_json(json: &str) -> Result<Vec<Self>, RequestError> {
        serde_json::from_str(json).map_err(RequestError::Placements)
    }
}

impl FromStr for Placement {
    type Err = PlacementRefusal;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "free" => Ok(Self::Free),
            "maximized" => Ok(Self::Maximized),
            "left" => Ok(Self::SnappedLeft),
            "right" => Ok(Self::SnappedRight),
            _ => Err(PlacementRefusal(text.to_owned())),
        }
    }
}

impl<'de> Deserialize<'de> for Placement {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests;
