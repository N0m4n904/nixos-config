// SPDX-License-Identifier: GPL-3.0-only
use crate::WindowAddressRefusal;
use serde::{Deserialize, Deserializer};
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowAddress(u64);

impl WindowAddress {
    pub(crate) fn from_event_field(digits: &str) -> Result<Self, WindowAddressRefusal> {
        u64::from_str_radix(digits, 16)
            .map(Self)
            .map_err(|source| WindowAddressRefusal::NotHex {
                text: digits.to_owned(),
                source,
            })
    }

    #[must_use]
    pub fn selector(self) -> String {
        format!("address:{self}")
    }
}

impl From<u64> for WindowAddress {
    fn from(address: u64) -> Self {
        Self(address)
    }
}

impl fmt::Display for WindowAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "0x{:x}", self.0)
    }
}

impl FromStr for WindowAddress {
    type Err = WindowAddressRefusal;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let digits = text
            .strip_prefix("0x")
            .ok_or_else(|| WindowAddressRefusal::NoHexPrefix(text.to_owned()))?;
        Self::from_event_field(digits)
    }
}

impl<'de> Deserialize<'de> for WindowAddress {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests;
