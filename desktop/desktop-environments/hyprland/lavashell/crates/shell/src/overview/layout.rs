// SPDX-License-Identifier: GPL-3.0-only
use lavashell::prelude::Dp;
use std::num::{NonZeroU16, NonZeroUsize};

pub fn column_count(width: Dp, cell: Dp, most: NonZeroU16) -> NonZeroUsize {
    let fitting = (1..=most.get())
        .rev()
        .find(|&count| cell * f64::from(count) <= width);
    NonZeroUsize::from(fitting.and_then(NonZeroU16::new).unwrap_or(NonZeroU16::MIN))
}

#[cfg(test)]
mod tests;
