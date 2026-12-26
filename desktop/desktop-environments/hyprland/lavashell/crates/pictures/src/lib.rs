// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod silhouette;

use hyprland_shell_data::apps::{AppIcon, IconFile};
use lavashell::prelude::{Image, PixelFormat, PixelSize};
use lavashell_draw_image::EncodedImage;
use resvg::{tiny_skia, usvg};
pub use silhouette::app_icon_silhouette;
use std::fs;
use std::path::Path;

#[must_use]
pub fn app_icon(icon: &AppIcon, pixels_per_side: u16) -> Option<Image> {
    match icon.file(pixels_per_side)? {
        IconFile::Png(file) => encoded_file(&file),
        IconFile::Svg(file) => canvas_image(drawn_svg(&file, pixels_per_side)?),
    }
}

#[must_use]
pub fn encoded_file(file: &Path) -> Option<Image> {
    let bytes = fs::read(file)
        .inspect_err(|failure| log::debug!("{} cannot be read: {failure}", file.display()))
        .ok()?;
    let size = EncodedImage::read(&bytes)
        .inspect_err(|failure| log::debug!("{} is no picture: {failure}", file.display()))
        .ok()?
        .size();
    Some(Image::encoded(bytes, size.width, size.height))
}

fn drawn_svg(file: &Path, pixels_per_side: u16) -> Option<tiny_skia::Pixmap> {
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
    Some(canvas)
}

fn canvas_image(canvas: tiny_skia::Pixmap) -> Option<Image> {
    let size = PixelSize {
        width: canvas.width(),
        height: canvas.height(),
    };
    Image::from_pixels(canvas.take(), size, PixelFormat::PremultipliedSrgbRgba8)
        .inspect_err(|failure| log::debug!("a drawn picture cannot be shown: {failure}"))
        .ok()
}
