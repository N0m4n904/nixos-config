// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod backdrop;
mod files;
mod prepared;

pub use backdrop::{BASE, draw_backdrop, draw_wallpaper};
pub use files::{ChoiceRefused, WallpaperFiles, WallpaperUnset};
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageError, ImageReader, RgbaImage};
use lavashell::prelude::{Image, PixelFormat, PixelSize};
pub use prepared::{MonitorPixels, PreparedWallpapers};
use std::io;
use std::path::{Path, PathBuf};

// The backdrop is the wallpaper blurred by 40 pixels of the monitor and dimmed to 55 % of its
// brightness. Blurring a copy shrunk to a tenth of the monitor takes a blur of 4 pixels, which
// stays smooth when the copy is stretched back over the monitor.
const BACKDROP_PERCENT: u32 = 10;
const BACKDROP_BLUR: f32 = 4.0;
const BACKDROP_BRIGHTNESS_PERCENT: u32 = 55;

pub struct Wallpaper(DynamicImage);

#[derive(Debug, thiserror::Error)]
#[error("the wallpaper {} cannot be read", file.display())]
pub struct WallpaperUnreadable {
    file: PathBuf,
    #[source]
    source: ImageError,
}

impl WallpaperUnreadable {
    fn is_missing_file(&self) -> bool {
        matches!(&self.source, ImageError::IoError(failure) if failure.kind() == io::ErrorKind::NotFound)
    }
}

impl Wallpaper {
    pub fn read(file: &Path) -> Result<Self, WallpaperUnreadable> {
        decode(file)
            .map(Self)
            .map_err(|source| WallpaperUnreadable {
                file: file.to_owned(),
                source,
            })
    }

    #[must_use]
    pub fn filling(&self, monitor: PixelSize) -> Option<Image> {
        let filling = (self.0).resize_to_fill(monitor.width, monitor.height, FilterType::Lanczos3);
        rgba_image(filling.into_rgba8())
    }

    #[must_use]
    pub fn backdrop(&self, monitor: PixelSize) -> Option<Image> {
        let shrunk = self.covering(share_of(monitor, BACKDROP_PERCENT));
        let mut blurred = image::imageops::blur(&shrunk, BACKDROP_BLUR);
        for pixel in blurred.pixels_mut() {
            for channel in &mut pixel.0[..3] {
                *channel = dimmed(*channel);
            }
        }
        rgba_image(blurred)
    }

    fn covering(&self, area: PixelSize) -> RgbaImage {
        let (width, height) = (self.0.width(), self.0.height());
        let (covering_width, covering_height) = if u64::from(area.width) * u64::from(height)
            >= u64::from(area.height) * u64::from(width)
        {
            (area.width, scaled(height, area.width, width))
        } else {
            (scaled(width, area.height, height), area.height)
        };
        image::imageops::thumbnail(&self.0, covering_width.max(1), covering_height.max(1))
    }
}

fn decode(file: &Path) -> Result<DynamicImage, ImageError> {
    let mut decoder = ImageReader::open(file)?
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut picture = DynamicImage::from_decoder(decoder)?;
    picture.apply_orientation(orientation);
    Ok(picture)
}

fn share_of(size: PixelSize, percent: u32) -> PixelSize {
    PixelSize {
        width: scaled(size.width, percent, 100),
        height: scaled(size.height, percent, 100),
    }
}

fn dimmed(channel: u8) -> u8 {
    u8::try_from(u32::from(channel) * BACKDROP_BRIGHTNESS_PERCENT / 100).unwrap_or(channel)
}

fn scaled(length: u32, numerator: u32, denominator: u32) -> u32 {
    let scaled = (u64::from(length) * u64::from(numerator)).div_ceil(u64::from(denominator.max(1)));
    u32::try_from(scaled).unwrap_or(length)
}

fn rgba_image(picture: RgbaImage) -> Option<Image> {
    let size = PixelSize {
        width: picture.width(),
        height: picture.height(),
    };
    Image::from_pixels(picture.into_raw(), size, PixelFormat::StraightSrgbRgba8)
        .inspect_err(|failure| log::debug!("a prepared wallpaper cannot be shown: {failure}"))
        .ok()
}
