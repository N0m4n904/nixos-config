// SPDX-License-Identifier: GPL-3.0-only
use hyprland_shell_data::apps::{AppIcon, IconFile};
use hyprland_shell_data::tray::{IconImage, Pixmap, TrayIcon};
use hyprland_shell_data::window_capture::WindowPicture;
use lavashell::prelude::{Image, PixelFormat, PixelSize};
use lavashell_draw_image::EncodedImage;
use resvg::{tiny_skia, usvg};
use std::fs;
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
    app_icon_of_side(icon, APP_ICON_PIXELS)
}

pub fn grid_app_icon(icon: &AppIcon) -> Option<Image> {
    app_icon_of_side(icon, GRID_ICON_PIXELS)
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

fn app_icon_of_side(icon: &AppIcon, pixels_per_side: u16) -> Option<Image> {
    match icon.file(pixels_per_side)? {
        IconFile::Png(file) => encoded_file(&file),
        IconFile::Svg(file) => drawn_svg(&file, pixels_per_side),
    }
}

pub fn png_thumbnail(png: &[u8]) -> Option<Image> {
    let picture = tiny_skia::Pixmap::decode_png(png)
        .inspect_err(|failure| log::debug!("a clipboard picture is no PNG: {failure}"))
        .ok()?;
    let width = u16::try_from(picture.width()).ok()?;
    let height = u16::try_from(picture.height()).ok()?;
    let (thumbnail_width, thumbnail_height) = thumbnail_size(width, height)?;
    let mut canvas =
        tiny_skia::Pixmap::new(u32::from(thumbnail_width), u32::from(thumbnail_height))?;
    let scale = tiny_skia::Transform::from_scale(
        f32::from(thumbnail_width) / f32::from(width),
        f32::from(thumbnail_height) / f32::from(height),
    );
    let smooth = tiny_skia::PixmapPaint {
        quality: tiny_skia::FilterQuality::Bicubic,
        ..tiny_skia::PixmapPaint::default()
    };
    canvas.draw_pixmap(0, 0, picture.as_ref(), &smooth, scale, None);
    canvas_image(canvas)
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
    canvas_image(canvas)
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
