// SPDX-License-Identifier: GPL-3.0-only
use super::{Behind, LettersUnlit, light};
use crate::GlassStyle;
use crate::relief::{Facet, Relief, ReliefSubject};
use lavashell::prelude::{
    Color, Density, Dp, Em, FontWeight, Image, ImageContent, PixelFormat, PixelImageError,
    PixelSize,
};

const SIDE: u16 = 40;

// Red on the left half, blue on the right half.
fn two_colored_wallpaper() -> Result<Image, PixelImageError> {
    let row = (0..SIDE).flat_map(|x| {
        if x < SIDE / 2 {
            [200, 0, 0, 255]
        } else {
            [0, 0, 200, 255]
        }
    });
    let bytes: Vec<u8> = (0..SIDE).flat_map(|_| row.clone()).collect();
    let size = PixelSize {
        width: SIDE.into(),
        height: SIDE.into(),
    };
    Image::from_pixels(bytes, size, PixelFormat::StraightSrgbRgba8)
}

fn lit_pixel(facet: Facet) -> Result<Option<[u8; 4]>, LettersUnlit> {
    let relief = Relief {
        subject: ReliefSubject {
            text: String::new(),
            style: GlassStyle {
                size: Dp::new(20.0),
                weight: FontWeight::BOLD,
                tracking: Em::ZERO,
                ink: Color::WHITE,
                ink_share: 0.2,
                frost: Dp::ZERO,
            },
            density: Density::ONE,
        },
        width: 1,
        height: 1,
        ink_start: 0,
        ink_width: 1.0,
        baseline: 1,
        facets: vec![facet],
    };
    let wallpaper = two_colored_wallpaper()?;
    let behind = Behind::new(&wallpaper, [SIDE.into(), SIDE.into()])?;
    let picture = light(&relief, &behind, [15.0, 15.0], 20.0)?;
    Ok(match picture.content() {
        ImageContent::Pixels { pixels, .. } => pixels.first().copied(),
        ImageContent::EncodedFile(_) => None,
    })
}

#[test]
fn flat_glass_shows_what_lies_behind_it_and_leaning_glass_what_lies_beside_it()
-> Result<(), LettersUnlit> {
    let flat = Facet {
        coverage: 1.0,
        ..Facet::default()
    };
    let leaning = Facet {
        lean: [0.9, 0.0],
        ..flat
    };
    assert!(matches!(lit_pixel(flat)?, Some([red, _, blue, 255]) if red > 200 && blue < 20));
    assert!(matches!(lit_pixel(leaning)?, Some([red, _, blue, 255]) if red < 20 && blue > 200));
    Ok(())
}

#[test]
fn a_pixel_outside_the_letters_carries_only_their_shadow() -> Result<(), LettersUnlit> {
    let shadow = Facet {
        shadow: 0.6,
        ..Facet::default()
    };
    assert_eq!(lit_pixel(shadow)?, Some([0, 0, 0, 153]));
    assert_eq!(lit_pixel(Facet::default())?, Some([0, 0, 0, 0]));
    Ok(())
}
