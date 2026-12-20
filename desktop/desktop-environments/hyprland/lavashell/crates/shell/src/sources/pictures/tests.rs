// SPDX-License-Identifier: GPL-3.0-only
use super::clipboard_thumbnail;
use image::{ImageFormat, ImageResult, RgbImage};
use std::io::Cursor;

fn encoded(format: ImageFormat) -> ImageResult<Vec<u8>> {
    let picture = RgbImage::from_pixel(400, 100, image::Rgb([200, 80, 40]));
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, format)?;
    Ok(bytes.into_inner())
}

#[test]
fn every_picture_format_cliphist_stores_gets_a_thumbnail_of_its_shape() -> ImageResult<()> {
    for format in [
        ImageFormat::Png,
        ImageFormat::Jpeg,
        ImageFormat::Gif,
        ImageFormat::Bmp,
        ImageFormat::Tiff,
    ] {
        let thumbnail = clipboard_thumbnail(&encoded(format)?).map(|shown| shown.dimensions());
        assert_eq!(thumbnail, Some((240, 60)), "{format:?}");
    }
    Ok(())
}

#[test]
fn bytes_that_are_no_picture_get_no_thumbnail() {
    assert!(clipboard_thumbnail(b"no picture").is_none());
}
