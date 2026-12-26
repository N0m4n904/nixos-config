// SPDX-License-Identifier: GPL-3.0-only
use std::num::NonZeroU32;
use std::ops::Range;
use wayland_client::protocol::wl_shm::Format;

const CHANNELS: usize = 4;
const OPAQUE: u8 = u8::MAX;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowPicture {
    pub width: u32,
    pub height: u32,
    pub straight_rgba: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PictureBounds {
    pub width: NonZeroU32,
    pub height: NonZeroU32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PixelLayout {
    Bgra,
    Bgrx,
    Rgba,
    Rgbx,
}

const PREFERRED_FORMATS: [(Format, PixelLayout); 4] = [
    (Format::Argb8888, PixelLayout::Bgra),
    (Format::Xrgb8888, PixelLayout::Bgrx),
    (Format::Abgr8888, PixelLayout::Rgba),
    (Format::Xbgr8888, PixelLayout::Rgbx),
];

pub(super) fn preferred_format(offered: &[Format]) -> Option<(Format, PixelLayout)> {
    PREFERRED_FORMATS
        .into_iter()
        .find(|(format, _)| offered.contains(format))
}

struct PremultipliedPixels {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

pub(super) struct CapturedPixels {
    pub layout: PixelLayout,
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
}

pub(super) fn window_picture(captured: CapturedPixels, bounds: PictureBounds) -> WindowPicture {
    let CapturedPixels {
        layout,
        width,
        height,
        mut bytes,
    } = captured;
    for pixel in bytes.as_chunks_mut::<CHANNELS>().0 {
        convert_to_rgba(layout, pixel);
    }
    let full = PremultipliedPixels {
        width,
        height,
        rgba: bytes,
    };
    let mut fitted = downscaled(full, bounds);
    for pixel in fitted.rgba.as_chunks_mut::<CHANNELS>().0 {
        divide_by_alpha(pixel);
    }
    WindowPicture {
        width: fitted.width,
        height: fitted.height,
        straight_rgba: fitted.rgba,
    }
}

fn divide_by_alpha([red, green, blue, alpha]: &mut [u8; CHANNELS]) {
    if matches!(*alpha, 0 | OPAQUE) {
        return;
    }
    for channel in [red, green, blue] {
        let straight =
            (u32::from(*channel) * u32::from(OPAQUE) + u32::from(*alpha) / 2) / u32::from(*alpha);
        *channel = u8::try_from(straight).unwrap_or(OPAQUE);
    }
}

fn convert_to_rgba(layout: PixelLayout, pixel: &mut [u8; CHANNELS]) {
    match layout {
        PixelLayout::Bgra => pixel.swap(0, 2),
        PixelLayout::Bgrx => {
            pixel.swap(0, 2);
            pixel[3] = OPAQUE;
        }
        PixelLayout::Rgba => {}
        PixelLayout::Rgbx => pixel[3] = OPAQUE,
    }
}

fn downscaled(source: PremultipliedPixels, bounds: PictureBounds) -> PremultipliedPixels {
    let (width, height) = fitted_size(source.width, source.height, bounds);
    if (width, height) == (source.width, source.height) {
        return source;
    }
    let columns = spans(source.width, width);
    let rows = spans(source.height, height);
    let source_row = source.width as usize * CHANNELS;
    let mut pixels = Vec::with_capacity(columns.len() * rows.len() * CHANNELS);
    for row in &rows {
        for column in &columns {
            let mut sums = [0_u64; CHANNELS];
            for line in row.clone() {
                let start = line * source_row;
                let area =
                    &source.rgba[start + column.start * CHANNELS..start + column.end * CHANNELS];
                for pixel in area.as_chunks::<CHANNELS>().0 {
                    for (sum, channel) in sums.iter_mut().zip(pixel) {
                        *sum += u64::from(*channel);
                    }
                }
            }
            let count = (row.len() * column.len()) as u64;
            pixels.extend(sums.map(|sum| average(sum, count)));
        }
    }
    PremultipliedPixels {
        width,
        height,
        rgba: pixels,
    }
}

fn average(sum: u64, count: u64) -> u8 {
    u8::try_from((sum + count / 2) / count).unwrap_or(u8::MAX)
}

fn fitted_size(width: u32, height: u32, bounds: PictureBounds) -> (u32, u32) {
    let (most_wide, most_high) = (bounds.width.get(), bounds.height.get());
    if width <= most_wide && height <= most_high {
        return (width, height);
    }
    if u64::from(width) * u64::from(most_high) >= u64::from(height) * u64::from(most_wide) {
        (most_wide, scaled(height, most_wide, width))
    } else {
        (scaled(width, most_high, height), most_high)
    }
}

fn scaled(length: u32, numerator: u32, denominator: u32) -> u32 {
    let shrunk = u64::from(length) * u64::from(numerator) / u64::from(denominator);
    u32::try_from(shrunk).map_or(length, |shrunk| shrunk.max(1))
}

fn spans(source: u32, target: u32) -> Vec<Range<usize>> {
    let edge = |index: u32| index as usize * source as usize / target as usize;
    (0..target)
        .map(|index| {
            let start = edge(index);
            start..edge(index + 1).max(start + 1)
        })
        .collect()
}

#[cfg(test)]
mod tests;
