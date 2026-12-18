// SPDX-License-Identifier: GPL-3.0-only
use hyprland_shell_data::apps::{AppIcon, IconFile};
use hyprland_shell_data::tray::{IconImage, Pixmap, TrayIcon};
use lavashell::prelude::{Image, PixelFormat, PixelSize};
use lavashell_draw_image::EncodedImage;
use resvg::{tiny_skia, usvg};
use std::fs;
use std::path::Path;

// Tray icons are drawn 16 logical pixels wide; this many pixels stay sharp up to scale 2.
const TRAY_ICON_PIXELS: u16 = 32;
// Dock icons are drawn 48 logical pixels wide; this many pixels stay sharp up to scale 2.
const APP_ICON_PIXELS: u16 = 96;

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
    match icon.file(APP_ICON_PIXELS)? {
        IconFile::Png(file) => encoded_file(&file),
        IconFile::Svg(file) => drawn_svg(&file, APP_ICON_PIXELS),
    }
}

fn drawn_svg(file: &Path, pixels_per_side: u16) -> Option<Image> {
    let bytes = fs::read(file)
        .inspect_err(|failure| log::debug!("{} cannot be read: {failure}", file.display()))
        .ok()?;
    let tree = usvg::Tree::from_data(&bytes, &usvg::Options::default())
        .inspect_err(|failure| log::debug!("{} is no SVG picture: {failure}", file.display()))
        .ok()?;
    let canvas_side = u32::from(pixels_per_side);
    let mut canvas = tiny_skia::Pixmap::new(canvas_side, canvas_side)?;
    let drawn = tree.size();
    let scale = f32::from(pixels_per_side) / drawn.width().max(drawn.height());
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut canvas.as_mut(),
    );
    let size = PixelSize {
        width: canvas_side,
        height: canvas_side,
    };
    Image::from_pixels(canvas.take(), size, PixelFormat::PremultipliedSrgbRgba8)
        .inspect_err(|failure| log::debug!("{} cannot be shown: {failure}", file.display()))
        .ok()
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
