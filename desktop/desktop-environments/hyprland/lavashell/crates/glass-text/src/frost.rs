// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::lighting::{Behind, Seen};
use crate::plane::Plane;
use num_traits::ToPrimitive;

// The blur gathers next to nothing from farther away than this many times its softness.
const GATHERED: f32 = 2.5;

/// What rough glass shows of the picture behind it: a blurred cutout.
pub struct Frosted {
    channels: [Plane; 3],
    corner: [f32; 2],
}

impl Frosted {
    /// The cutout covers `size` from `corner` on and `reach` around it. `softness` is how far the
    /// glass blurs.
    pub fn over(
        behind: &Behind<'_>,
        corner: [f32; 2],
        size: [u16; 2],
        reach: f32,
        softness: f32,
    ) -> Self {
        let margin = (reach + softness * GATHERED).ceil().to_u16().unwrap_or(0);
        let around = |length: u16| length.saturating_add(margin.saturating_mul(2));
        let [width, height] = size.map(around);
        let corner = corner.map(|place| place - f32::from(margin));
        let channels = [0, 1, 2].map(|channel| {
            Plane::from_fn(width, height, |x, y| {
                let at = [corner[0] + f32::from(x), corner[1] + f32::from(y)];
                behind.channel(at, channel)
            })
            .blurred(softness)
        });
        Self { channels, corner }
    }
}

impl Seen for Frosted {
    fn channel(&self, at: [f32; 2], channel: usize) -> f32 {
        self.channels[channel].between([at[0] - self.corner[0], at[1] - self.corner[1]])
    }
}
