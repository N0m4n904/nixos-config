// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use hyprland_pictures::encoded_file;
use hyprland_shell_data::apps::AppIcon;
use hyprland_shell_data::tray::{IconImage, Pixmap, TrayIcon};
use hyprland_shell_data::window_capture::WindowPicture;
use lavashell::prelude::{Image, PixelFormat, PixelSize};
use std::path::Path;

// Tray icons are drawn 16 logical pixels wide; this many pixels stay sharp up to scale 2.
const TRAY_ICON_PIXELS: u16 = 32;
// Dock icons are drawn 48 logical pixels wide; this many pixels stay sharp up to scale 2.
const APP_ICON_PIXELS: u16 = 96;
// Overview app grid icons are drawn 64 logical pixels wide; this many pixels stay sharp up to
// scale 2.
const GRID_ICON_PIXELS: u16 = 128;
// Clipboard thumbnails are drawn at most 40 logical pixels high and 120 wide; these stay sharp
// up to scale 2.
const THUMBNAIL_HEIGHT_PIXELS: u16 = 80;
const THUMBNAIL_WIDTH_PIXELS: u16 = 240;

pub fn album_art(file: &Path) -> Option<Image> {
    encoded_file(file)
}

pub fn tray_icon(icon: &TrayIcon) -> Option<Image> {
    match icon.image(TRAY_ICON_PIXELS)? {
        IconImage::PngFile(file) => encoded_file(&file),
        IconImage::Pixels(pixmap) => pixels(&pixmap),
    }
}

pub fn app_icon(icon: &AppIcon) -> Option<Image> {
    hyprland_pictures::app_icon(icon, APP_ICON_PIXELS)
}

pub fn grid_app_icon(icon: &AppIcon) -> Option<Image> {
    hyprland_pictures::app_icon(icon, GRID_ICON_PIXELS)
}

pub fn window_picture(picture: WindowPicture) -> Option<Image> {
    let size = PixelSize {
        width: picture.width,
        height: picture.height,
    };
    Image::from_pixels(
        picture.premultiplied_rgba,
        size,
        PixelFormat::PremultipliedSrgbRgba8,
    )
    .inspect_err(|failure| log::debug!("a window picture cannot be shown: {failure}"))
    .ok()
}

pub fn clipboard_thumbnail(encoded: &[u8]) -> Option<Image> {
    let picture = image::load_from_memory(encoded)
        .inspect_err(|failure| log::debug!("a clipboard picture cannot be decoded: {failure}"))
        .ok()?;
    let width = u16::try_from(picture.width()).ok()?;
    let height = u16::try_from(picture.height()).ok()?;
    let (thumbnail_width, thumbnail_height) = thumbnail_size(width, height)?;
    let thumbnail = image::imageops::thumbnail(
        &picture,
        u32::from(thumbnail_width),
        u32::from(thumbnail_height),
    );
    let size = PixelSize {
        width: thumbnail.width(),
        height: thumbnail.height(),
    };
    Image::from_pixels(thumbnail.into_raw(), size, PixelFormat::StraightSrgbRgba8)
        .inspect_err(|failure| log::debug!("a clipboard thumbnail cannot be shown: {failure}"))
        .ok()
}

fn thumbnail_size(width: u16, height: u16) -> Option<(u16, u16)> {
    let (width, height) = (u32::from(width), u32::from(height));
    let tallest = u32::from(THUMBNAIL_HEIGHT_PIXELS).min(height);
    let widest = u32::from(THUMBNAIL_WIDTH_PIXELS);
    let width_at_tallest = width * tallest / height;
    let (fitted_width, fitted_height) = if width_at_tallest <= widest {
        (width_at_tallest, tallest)
    } else {
        (widest, height * widest / width)
    };
    Some((
        u16::try_from(fitted_width.max(1)).ok()?,
        u16::try_from(fitted_height.max(1)).ok()?,
    ))
}

fn pixels(pixmap: &Pixmap) -> Option<Image> {
    let bytes: Vec<u8> = pixmap.straight_rgba().into_iter().flatten().collect();
    let size = PixelSize {
        width: pixmap.width,
        height: pixmap.height,
    };
    Image::from_pixels(bytes, size, PixelFormat::StraightSrgbRgba8)
        .inspect_err(|failure| log::debug!("a tray pixmap cannot be shown: {failure}"))
        .ok()
}
