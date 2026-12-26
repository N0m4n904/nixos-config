// SPDX-License-Identifier: GPL-3.0-only
use crate::relief::{Facet, Relief};
use lavashell::prelude::{
    Color, Gamut, Image, ImageContent, PixelFormat, PixelImageError, PixelSize,
};
use num_traits::ToPrimitive;

// The look of the glass, chosen on the design draft.
const REACH: f32 = 0.3;
const SMALLEST_REACH: f32 = 8.0;
// Red bends a little less and blue a little more than green.
const BEND_BY_CHANNEL: [f32; 3] = [0.9, 1.0, 1.1];
const SATURATION: f32 = 1.35;
const BRIGHTNESS: f32 = 1.16;
const LIFT: f32 = 8.0 / 255.0;

/// The picture behind the letters, stretched over the whole surface.
pub struct Behind<'image> {
    pixels: &'image [[u8; 4]],
    size: PixelSize,
    per_surface_pixel: [f32; 2],
}

#[derive(Debug, thiserror::Error)]
pub enum LettersUnlit {
    #[error("the wallpaper is not made of plain pixels")]
    NoPlainPixels,
    #[error("the lit letters are no picture")]
    Picture(#[from] PixelImageError),
}

impl<'image> Behind<'image> {
    pub const BLACK: Self = Self {
        pixels: &[[0, 0, 0, u8::MAX]],
        size: PixelSize {
            width: 1,
            height: 1,
        },
        per_surface_pixel: [1.0; 2],
    };

    pub fn new(picture: &'image Image, surface: [f32; 2]) -> Result<Self, LettersUnlit> {
        let ImageContent::Pixels {
            pixels,
            format: PixelFormat::StraightSrgbRgba8,
        } = picture.content()
        else {
            return Err(LettersUnlit::NoPlainPixels);
        };
        let (width, height) = picture.dimensions();
        if pixels.is_empty() {
            return Err(LettersUnlit::NoPlainPixels);
        }
        let stretch =
            |picture: u32, surface: f32| picture.to_f32().unwrap_or(1.0) / surface.max(1.0);
        Ok(Self {
            pixels,
            size: PixelSize { width, height },
            per_surface_pixel: [stretch(width, surface[0]), stretch(height, surface[1])],
        })
    }

    fn channel(&self, at: [f32; 2], channel: usize) -> f32 {
        let (left, right, across) = neighbours(at[0] * self.per_surface_pixel[0], self.size.width);
        let (up, down, along) = neighbours(at[1] * self.per_surface_pixel[1], self.size.height);
        let row = self.size.width.to_usize().unwrap_or(0);
        let cell = |x: usize, y: usize| f32::from(self.pixels[y * row + x][channel]);
        let upper = mix(cell(left, up), cell(right, up), across);
        let lower = mix(cell(left, down), cell(right, down), across);
        mix(upper, lower, along) / f32::from(u8::MAX)
    }
}

fn neighbours(at: f32, length: u32) -> (usize, usize, f32) {
    let last = length.saturating_sub(1);
    let at = at.clamp(0.0, last.to_f32().unwrap_or(0.0));
    let (first, last) = (at.to_usize().unwrap_or(0), last.to_usize().unwrap_or(0));
    (first.min(last), (first + 1).min(last), at.fract())
}

fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

pub fn light(
    relief: &Relief,
    behind: &Behind<'_>,
    corner: [f32; 2],
    size: f32,
) -> Result<Image, LettersUnlit> {
    let ink = ink_channels(relief.subject.style.ink);
    let reach = size * REACH + SMALLEST_REACH;
    let places = (0..relief.height).flat_map(|y| (0..relief.width).map(move |x| (x, y)));
    let bytes: Vec<u8> = (places.zip(&relief.facets))
        .flat_map(|((x, y), facet)| {
            let at = [corner[0] + f32::from(x), corner[1] + f32::from(y)];
            over_shadow(facet, seen_through(facet, behind, at, reach, ink))
        })
        .collect();
    Image::from_pixels(
        bytes,
        PixelSize {
            width: relief.width.into(),
            height: relief.height.into(),
        },
        PixelFormat::StraightSrgbRgba8,
    )
    .map_err(LettersUnlit::Picture)
}

fn seen_through(
    facet: &Facet,
    behind: &Behind<'_>,
    at: [f32; 2],
    reach: f32,
    ink: [f32; 3],
) -> [f32; 3] {
    if facet.coverage == 0.0 {
        return [0.0; 3];
    }
    let mut seen = [0.0; 3];
    for (channel, (seen, bend)) in seen.iter_mut().zip(BEND_BY_CHANNEL).enumerate() {
        let bent = [
            at[0] + facet.lean[0] * reach * bend,
            at[1] + facet.lean[1] * reach * bend,
        ];
        *seen = behind.channel(bent, channel);
    }
    let grey = seen.iter().sum::<f32>() / 3.0;
    let mut color = ink;
    for (color, seen) in color.iter_mut().zip(seen) {
        let vivid = mix(grey, seen, SATURATION).max(0.0);
        let clear = (vivid * BRIGHTNESS + LIFT).min(1.0);
        *color = mix(clear, *color, facet.ink);
    }
    color
}

fn over_shadow(facet: &Facet, color: [f32; 3]) -> [u8; 4] {
    let alpha = facet.coverage + facet.shadow * (1.0 - facet.coverage);
    let share = if alpha > 0.0 {
        facet.coverage / alpha
    } else {
        0.0
    };
    let [red, green, blue] = color.map(|channel| byte(channel * share));
    [red, green, blue, byte(alpha)]
}

fn byte(share: f32) -> u8 {
    (share.clamp(0.0, 1.0) * f32::from(u8::MAX))
        .round()
        .to_u8()
        .unwrap_or(u8::MAX)
}

fn ink_channels(ink: Color) -> [f32; 3] {
    (ink.to_encoded(Gamut::Srgb)).map(|channel| channel.to_f32().unwrap_or(1.0))
}

#[cfg(test)]
mod tests;
