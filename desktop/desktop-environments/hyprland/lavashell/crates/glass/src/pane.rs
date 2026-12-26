// SPDX-License-Identifier: GPL-3.0-only
use crate::{HAIRLINE, vertical_shading};
use lavashell::prelude::*;

const BENDING: Backdrop = Backdrop {
    blur: constant!(NonNegativeDp::try_new(Dp::new(2.5))),
    glass: Some(Glass {
        refraction: constant!(NonNegativeDp::try_new(Dp::new(34.0))),
        dispersion: constant!(NonNegativeDp::try_new(Dp::new(3.0))),
        rim: constant!(NonNegative::try_new(0.55)),
    }),
};
const TOP_EDGE: Shadow = constant!(Shadow::new(
    Color::WHITE.with_alpha(0.16),
    Dp::ZERO,
    Point::new(Dp::ZERO, Dp::new(1.0))
))
.inset(true);
const NEAR_SHADOW: Shadow = constant!(Shadow::new(
    Color::rgba(0x00_00_00, 0x4d),
    Dp::new(8.0),
    Point::new(Dp::ZERO, Dp::new(2.0))
));
const FAR_SHADOW: Shadow = constant!(Shadow::new(
    Color::rgba(0x00_00_00, 0x80),
    Dp::new(44.0),
    Point::new(Dp::ZERO, Dp::new(18.0))
));

const BUTTON_SHADOW: Shadow = constant!(Shadow::new(
    Color::rgba(0x00_00_00, 0x40),
    Dp::new(3.0),
    Point::new(Dp::ZERO, Dp::new(1.0))
));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneTint {
    Clear,
    /// Dark enough for small colored text on any wallpaper.
    Smoky,
}

/// Clear glass that bends the picture behind its edge.
#[must_use]
pub fn pane(size: Size, tint: PaneTint) -> Material {
    let darkness = match tint {
        PaneTint::Clear => 0.25,
        PaneTint::Smoky => 0.6,
    };
    Material::new(Color::rgb(0x16_18_20).with_alpha(darkness))
        .backdrop(BENDING)
        .shading(sheen(size))
        .border(Stroke::solid(Color::WHITE.with_alpha(0.015), HAIRLINE))
        .shadow(TOP_EDGE)
        .shadow(NEAR_SHADOW)
        .shadow(FAR_SHADOW)
}

/// A button or badge on a pane, which leaves the wallpaper in it as clear as the pane does.
#[must_use]
pub fn button_on_pane(diameter: Dp) -> Material {
    Material::new(Color::WHITE.with_alpha(0.03))
        .shading(vertical_shading(
            diameter,
            &[
                ColorStop::new(0.0, Color::WHITE.with_alpha(0.09)),
                ColorStop::new(1.0, Color::WHITE.with_alpha(0.02)),
            ],
        ))
        .border(Stroke::solid(Color::WHITE.with_alpha(0.05), HAIRLINE))
        .shadow(TOP_EDGE)
        .shadow(BUTTON_SHADOW)
}

/// Marks something that lies on the wallpaper without a pane of its own.
#[must_use]
pub fn mark_on_wallpaper(height: Dp) -> Material {
    Material::new(Color::WHITE.with_alpha(0.008))
        .shading(vertical_shading(
            height,
            &[
                ColorStop::new(0.0, Color::WHITE.with_alpha(0.035)),
                ColorStop::new(1.0, Color::WHITE.with_alpha(0.006)),
            ],
        ))
        .border(Stroke::solid(Color::WHITE.with_alpha(0.03), HAIRLINE))
        .shadow(TOP_EDGE)
        .shadow(BUTTON_SHADOW)
}

// Light falling in from the top left, at 45 degrees across the whole pane.
fn sheen(size: Size) -> Gradient {
    let reach = (size.width + size.height) / 4.0;
    let (middle, center) = (size.width / 2.0, size.height / 2.0);
    let diagonal = GradientKind::Linear {
        from: Point::new(middle - reach, center - reach),
        to: Point::new(middle + reach, center + reach),
    };
    let stops = [
        ColorStop::new(0.0, Color::WHITE.with_alpha(0.014)),
        ColorStop::new(0.45, Color::WHITE.with_alpha(0.001)),
        ColorStop::new(1.0, Color::WHITE.with_alpha(0.007)),
    ];
    Gradient::new(diagonal, stops)
}
