// SPDX-License-Identifier: GPL-3.0-only
use crate::RequestError;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IntegerOption {
    WindowRounding,
}

impl IntegerOption {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::WindowRounding => "decoration:rounding",
        }
    }

    pub(crate) fn value_from_json(self, json: &str) -> Result<i64, RequestError> {
        (serde_json::from_str::<IntegerOptionAnswer>(json))
            .map(|answer| answer.int)
            .map_err(|source| RequestError::Option {
                option: self.name(),
                source,
            })
    }
}

#[derive(Deserialize)]
struct IntegerOptionAnswer {
    int: i64,
}

#[cfg(test)]
mod tests;
