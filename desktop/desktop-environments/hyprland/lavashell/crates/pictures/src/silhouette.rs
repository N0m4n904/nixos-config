// SPDX-License-Identifier: GPL-3.0-only
use crate::{canvas_image, drawn_svg};
use hyprland_shell_data::apps::{AppIcon, IconFile};
use lavashell::prelude::Image;
use resvg::tiny_skia::{Pixmap, PremultipliedColorU8};

/// The outline of an icon filled with black, as see-through as the icon is.
#[must_use]
pub fn app_icon_silhouette(icon: &AppIcon, pixels_per_side: u16) -> Option<Image> {
    let mut canvas = match icon.file(pixels_per_side)? {
        IconFile::Png(file) => Pixmap::load_png(&file)
            .inspect_err(|failure| log::debug!("{} is no picture: {failure}", file.display()))
            .ok()?,
        IconFile::Svg(file) => drawn_svg(&file, pixels_per_side)?,
    };
    for pixel in canvas.pixels_mut() {
        *pixel = PremultipliedColorU8::from_rgba(0, 0, 0, pixel.alpha())?;
    }
    canvas_image(canvas)
}
