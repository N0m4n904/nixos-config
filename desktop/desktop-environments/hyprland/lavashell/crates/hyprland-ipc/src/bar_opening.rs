// SPDX-License-Identifier: GPL-3.0-only
use crate::BarOpeningRefusal;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarOpening {
    Upward,
    Downward,
}

impl FromStr for BarOpening {
    type Err = BarOpeningRefusal;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "up" => Ok(Self::Upward),
            "down" => Ok(Self::Downward),
            _ => Err(BarOpeningRefusal(text.to_owned())),
        }
    }
}
