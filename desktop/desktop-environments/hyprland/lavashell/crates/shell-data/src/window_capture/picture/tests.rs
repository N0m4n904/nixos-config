// SPDX-License-Identifier: GPL-3.0-only
use super::*;

fn bounds(width: u32, height: u32) -> Option<PictureBounds> {
    Some(PictureBounds {
        width: NonZeroU32::new(width)?,
        height: NonZeroU32::new(height)?,
    })
}

fn captured(layout: PixelLayout, width: u32, height: u32, bytes: Vec<u8>) -> CapturedPixels {
    CapturedPixels {
        layout,
        width,
        height,
        bytes,
    }
}

#[test]
fn blue_green_red_pixels_turn_into_red_green_blue() -> Result<(), &'static str> {
    let bounds = bounds(8, 8).ok_or("zero bounds")?;
    let pixels = vec![10, 20, 30, 128, 1, 2, 3, 0];
    let picture = window_picture(captured(PixelLayout::Bgra, 2, 1, pixels), bounds);
    assert_eq!(picture.premultiplied_rgba, [30, 20, 10, 128, 3, 2, 1, 0]);
    Ok(())
}

#[test]
fn formats_without_alpha_become_opaque() -> Result<(), &'static str> {
    let bounds = bounds(8, 8).ok_or("zero bounds")?;
    let bgrx = window_picture(
        captured(PixelLayout::Bgrx, 1, 1, vec![10, 20, 30, 7]),
        bounds,
    );
    let rgbx = window_picture(
        captured(PixelLayout::Rgbx, 1, 1, vec![10, 20, 30, 7]),
        bounds,
    );
    assert_eq!(bgrx.premultiplied_rgba, [30, 20, 10, 255]);
    assert_eq!(rgbx.premultiplied_rgba, [10, 20, 30, 255]);
    Ok(())
}

#[test]
fn the_first_offered_format_in_preference_order_is_chosen() {
    let offered = [Format::Xbgr8888, Format::Xrgb8888, Format::Rgb565];
    assert_eq!(
        preferred_format(&offered),
        Some((Format::Xrgb8888, PixelLayout::Bgrx))
    );
    assert_eq!(preferred_format(&[Format::Rgb565]), None);
}

#[test]
fn a_picture_shrinks_to_fit_its_bounds_and_keeps_its_aspect() -> Result<(), &'static str> {
    let bounds = bounds(480, 270).ok_or("zero bounds")?;
    assert_eq!(fitted_size(3440, 1440, bounds), (480, 200));
    assert_eq!(fitted_size(1000, 1500, bounds), (180, 270));
    assert_eq!(fitted_size(300, 100, bounds), (300, 100));
    assert_eq!(fitted_size(4000, 1, bounds), (480, 1));
    Ok(())
}

#[test]
fn shrinking_averages_the_pixels_each_target_pixel_covers() -> Result<(), &'static str> {
    let bounds = bounds(2, 1).ok_or("zero bounds")?;
    let row = |left: u8, right: u8| [[left; 4], [left; 4], [right; 4], [right; 4]].concat();
    let pixels = [row(0, 200), row(100, 255)].concat();
    let picture = window_picture(captured(PixelLayout::Rgba, 4, 2, pixels), bounds);
    assert_eq!((picture.width, picture.height), (2, 1));
    assert_eq!(
        picture.premultiplied_rgba,
        [50, 50, 50, 50, 228, 228, 228, 228]
    );
    Ok(())
}
