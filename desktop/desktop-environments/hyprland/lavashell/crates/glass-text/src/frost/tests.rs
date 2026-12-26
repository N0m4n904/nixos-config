// SPDX-License-Identifier: GPL-3.0-only
use super::{FrostSubject, Frosted};
use crate::lighting::{Behind, LettersUnlit, Seen};
use lavashell::prelude::{Density, Dp, Image, PixelFormat, PixelSize, Size, Viewport};

const SIDE: u16 = 80;
const EDGE: u16 = SIDE / 2;
const MIDDLE: f32 = 40.0;

// Black on the left half, white on the right half.
fn half_white_picture() -> Result<Image, LettersUnlit> {
    let row = (0..SIDE).flat_map(|x| {
        let shade = if x < EDGE { 0 } else { u8::MAX };
        [shade, shade, shade, u8::MAX]
    });
    let bytes: Vec<u8> = (0..SIDE).flat_map(|_| row.clone()).collect();
    let size = PixelSize {
        width: SIDE.into(),
        height: SIDE.into(),
    };
    Ok(Image::from_pixels(
        bytes,
        size,
        PixelFormat::StraightSrgbRgba8,
    )?)
}

fn frosted(picture: &Image, softness: f32) -> Result<Frosted, LettersUnlit> {
    let side = Dp::new(SIDE.into());
    let subject = FrostSubject {
        wallpaper: Some(picture.id()),
        viewport: Viewport {
            size: Size::new(side, side),
            density: Density::ONE,
        },
    };
    let surface = [SIDE.into(), SIDE.into()];
    let behind = Behind::new(picture, surface)?;
    Ok(Frosted::over(subject, &behind, surface, softness))
}

#[test]
fn frost_turns_a_hard_edge_into_a_soft_one() -> Result<(), LettersUnlit> {
    let picture = half_white_picture()?;
    let behind = Behind::new(&picture, [SIDE.into(), SIDE.into()])?;
    let frosted = frosted(&picture, 6.0)?;
    let beside_edge = [MIDDLE - 4.0, MIDDLE];
    assert!(behind.channel(beside_edge, 0) < 0.01);
    assert!((0.1..0.45).contains(&frosted.channel(beside_edge, 0)));
    let far_from_edge = [MIDDLE - 20.0, MIDDLE];
    assert!(frosted.channel(far_from_edge, 0) < 0.02);
    Ok(())
}

#[test]
fn frost_keeps_an_even_picture_even_up_to_the_edge_of_the_surface() -> Result<(), LettersUnlit> {
    let picture = half_white_picture()?;
    let frosted = frosted(&picture, 4.0)?;
    assert!(frosted.channel([79.0, 0.0], 0) > 0.98);
    Ok(())
}
