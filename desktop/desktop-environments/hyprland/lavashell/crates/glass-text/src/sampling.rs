// SPDX-License-Identifier: GPL-3.0-only
use lavashell::prelude::PixelSize;
use num_traits::ToPrimitive;

/// The value at a place between the pixels of a picture. A place outside has that of the nearest
/// edge.
pub fn between_pixels(at: [f32; 2], size: PixelSize, pixel: impl Fn(u32, u32) -> f32) -> f32 {
    let (left, right, across) = neighbours(at[0], size.width);
    let (up, down, along) = neighbours(at[1], size.height);
    let upper = mix(pixel(left, up), pixel(right, up), across);
    let lower = mix(pixel(left, down), pixel(right, down), across);
    mix(upper, lower, along)
}

fn neighbours(at: f32, length: u32) -> (u32, u32, f32) {
    let last = length.saturating_sub(1);
    let at = at.clamp(0.0, last.to_f32().unwrap_or(0.0));
    let first = at.to_u32().unwrap_or(0);
    (first.min(last), (first + 1).min(last), at.fract())
}

pub fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}
