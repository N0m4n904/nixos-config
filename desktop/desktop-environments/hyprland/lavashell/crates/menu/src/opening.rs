// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use lavashell::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MenuOpening {
    TowardEnd { from_start: Dp },
    TowardStart { from_end: Dp },
}

impl MenuOpening {
    #[must_use]
    pub fn toward_room(at: Dp, length: Dp) -> Self {
        if at < length / 2.0 {
            Self::TowardEnd { from_start: at }
        } else {
            Self::TowardStart {
                from_end: length - at,
            }
        }
    }

    #[must_use]
    pub fn placement(self) -> AxisPlacement {
        match self {
            Self::TowardEnd { .. } => AxisPlacement::Start(Extent::Content),
            Self::TowardStart { .. } => AxisPlacement::End(Extent::Content),
        }
    }

    pub fn start_margin(self) -> Result<FiniteDp, NumberError> {
        match self {
            Self::TowardEnd { from_start } => FiniteDp::try_new(from_start),
            Self::TowardStart { .. } => Ok(FiniteDp::default()),
        }
    }

    pub fn end_margin(self) -> Result<FiniteDp, NumberError> {
        match self {
            Self::TowardEnd { .. } => Ok(FiniteDp::default()),
            Self::TowardStart { from_end } => FiniteDp::try_new(from_end),
        }
    }
}
