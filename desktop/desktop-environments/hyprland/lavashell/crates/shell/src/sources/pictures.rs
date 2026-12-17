// SPDX-License-Identifier: GPL-3.0-only
use hyprland_shell_data::tray::{IconImage, Pixmap, TrayIcon};
use lavashell::prelude::{Image, PixelFormat, PixelSize};
use lavashell_draw_image::EncodedImage;
use std::fs;
use std::path::Path;

// Tray icons are drawn 16 logical pixels wide; this many pixels stay sharp up to scale 2.
const TRAY_ICON_PIXELS: u16 = 32;

pub fn album_art(file: &Path) -> Option<Image> {
    encoded_file(file)
}

pub fn tray_icon(icon: &TrayIcon) -> Option<Image> {
    match icon.image(TRAY_ICON_PIXELS)? {
        IconImage::PngFile(file) => encoded_file(&file),
        IconImage::Pixels(pixmap) => pixels(&pixmap),
    }
}

fn encoded_file(file: &Path) -> Option<Image> {
    let bytes = fs::read(file)
        .inspect_err(|failure| log::debug!("{} cannot be read: {failure}", file.display()))
        .ok()?;
    let size = EncodedImage::read(&bytes)
        .inspect_err(|failure| log::debug!("{} is no picture: {failure}", file.display()))
        .ok()?
        .size();
    Some(Image::encoded(bytes, size.width, size.height))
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
