// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use lavashell::prelude::Dp;
use num_traits::ToPrimitive;
use std::num::NonZeroUsize;

/// How many cells fit below each other, at least one.
pub fn rows(height: Dp, cell: Dp) -> NonZeroUsize {
    ((height / cell).to_usize())
        .and_then(NonZeroUsize::new)
        .unwrap_or(NonZeroUsize::MIN)
}
