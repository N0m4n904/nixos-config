// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::lighting::{Behind, Seen};
use crate::plane::Plane;
use lavashell::prelude::{UniqueId, Viewport};
use num_traits::ToPrimitive;

// A blurred picture has no detail finer than this many pixels.
const GRAIN: f32 = 4.0;
const SAMPLES: [[f32; 2]; 4] = [[1.0, 1.0], [3.0, 1.0], [1.0, 3.0], [3.0, 3.0]];

#[derive(Clone, Debug, PartialEq)]
pub struct FrostSubject {
    pub wallpaper: Option<UniqueId>,
    pub viewport: Viewport,
}

/// What rough glass shows of the picture behind it, blurred once for the whole surface.
pub struct Frosted {
    pub subject: FrostSubject,
    channels: [Plane; 3],
}

impl Frosted {
    /// `softness` is how far the glass blurs, in pixels like the size of the `surface`.
    pub fn over(
        subject: FrostSubject,
        behind: &Behind<'_>,
        surface: [f32; 2],
        softness: f32,
    ) -> Self {
        let [width, height] = surface.map(|length| {
            let grains = (length / GRAIN).ceil().to_u16();
            grains.unwrap_or(u16::MAX).max(1)
        });
        let channels = [0, 1, 2].map(|channel| {
            Plane::from_fn(width, height, |x, y| {
                let corner = [f32::from(x) * GRAIN, f32::from(y) * GRAIN];
                let shades = SAMPLES.map(|[right, down]| {
                    behind.channel([corner[0] + right, corner[1] + down], channel)
                });
                shades.iter().sum::<f32>() / 4.0
            })
            .blurred(softness / GRAIN)
        });
        Self { subject, channels }
    }
}

impl Seen for Frosted {
    fn channel(&self, at: [f32; 2], channel: usize) -> f32 {
        self.channels[channel].between(at.map(|place| place / GRAIN - 0.5))
    }
}
