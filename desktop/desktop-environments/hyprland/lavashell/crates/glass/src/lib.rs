// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod pane;
pub mod tint;
pub mod type_size;

use lavashell::prelude::*;
pub use pane::{PaneTint, button_on_pane, mark_on_wallpaper, pane};
use std::time::Duration;

const HAIRLINE: NonNegativeDp = constant!(NonNegativeDp::try_new(Dp::new(1.0)));
const SHADOW_BLACK: Color = Color::rgb(0x00_00_00);
const LIST_FADE: Color = Color::rgb(0x1b_21_30);
const RIM_OFFSET: Point = Point::new(Dp::ZERO, Dp::new(1.0));
const BAR_RIM: Shadow = constant!(Shadow::new(
    Color::WHITE.with_alpha(0.6),
    Dp::ZERO,
    RIM_OFFSET
))
.inset(true);
const INACTIVE_BAR_RIM: Shadow = constant!(Shadow::new(
    Color::WHITE.with_alpha(0.28),
    Dp::ZERO,
    RIM_OFFSET
))
.inset(true);
const BUTTON_RIM: Shadow = constant!(Shadow::new(
    Color::WHITE.with_alpha(0.55),
    Dp::ZERO,
    RIM_OFFSET
))
.inset(true);
const CARD_RIM: Shadow = constant!(Shadow::new(
    Color::WHITE.with_alpha(0.35),
    Dp::ZERO,
    RIM_OFFSET
))
.inset(true);
const LIT_RIM: Shadow = constant!(Shadow::new(
    Color::WHITE.with_alpha(0.8),
    Dp::ZERO,
    RIM_OFFSET
))
.inset(true);
const BACKDROP: Backdrop = Backdrop {
    blur: constant!(NonNegativeDp::try_new(Dp::new(20.0))),
    glass: None,
};

#[must_use]
pub fn ink(activation: WindowActivation) -> Color {
    match activation {
        WindowActivation::Active => Color::WHITE,
        WindowActivation::Inactive => Color::WHITE.with_alpha(0.62),
    }
}

#[must_use]
pub fn opening_motion() -> Spring {
    spring!(Duration::from_millis(280), 0.86)
}

#[must_use]
pub fn bar(activation: WindowActivation, height: Dp) -> Material {
    match activation {
        WindowActivation::Active => Material::new(Color::rgba(0x16_18_20, 0x61))
            .backdrop(BACKDROP)
            .shading(vertical_shading(
                height,
                &[
                    ColorStop::new(0.0, Color::WHITE.with_alpha(0.20)),
                    ColorStop::new(0.6, Color::WHITE.with_alpha(0.06)),
                    ColorStop::new(1.0, Color::WHITE.with_alpha(0.10)),
                ],
            ))
            .border(Stroke::solid(Color::WHITE.with_alpha(0.14), HAIRLINE))
            .shadow(BAR_RIM),
        WindowActivation::Inactive => Material::new(Color::rgba(0x16_18_20, 0x7a))
            .backdrop(BACKDROP)
            .shading(vertical_shading(
                height,
                &[
                    ColorStop::new(0.0, Color::WHITE.with_alpha(0.10)),
                    ColorStop::new(1.0, Color::WHITE.with_alpha(0.03)),
                ],
            ))
            .border(Stroke::solid(Color::WHITE.with_alpha(0.08), HAIRLINE))
            .shadow(INACTIVE_BAR_RIM),
    }
}

#[must_use]
pub fn grip(activation: WindowActivation) -> Material {
    let glow = match activation {
        WindowActivation::Active => constant!(Shadow::new(
            Color::WHITE.with_alpha(0.6),
            Dp::new(6.0),
            Point::new(Dp::ZERO, Dp::ZERO),
        )),
        WindowActivation::Inactive => constant!(Shadow::new(
            Color::WHITE.with_alpha(0.3),
            Dp::new(6.0),
            Point::new(Dp::ZERO, Dp::ZERO),
        )),
    };
    let fill = match activation {
        WindowActivation::Active => Color::WHITE.with_alpha(0.7),
        WindowActivation::Inactive => Color::WHITE.with_alpha(0.35),
    };
    Material::new(fill).shadow(glow)
}

#[must_use]
pub fn button(diameter: Dp) -> Material {
    Material::new(Color::WHITE.with_alpha(0.08))
        .shading(vertical_shading(
            diameter,
            &[
                ColorStop::new(0.0, Color::WHITE.with_alpha(0.28)),
                ColorStop::new(1.0, Color::WHITE.with_alpha(0.08)),
            ],
        ))
        .border(Stroke::solid(Color::WHITE.with_alpha(0.16), HAIRLINE))
        .shadow(BUTTON_RIM)
        .shadow(constant!(Shadow::new(
            SHADOW_BLACK.with_alpha(0.25),
            Dp::new(3.0),
            Point::new(Dp::ZERO, Dp::new(1.0)),
        )))
}

#[must_use]
pub fn hover_button(diameter: Dp) -> StateStyles {
    let round = Corners::all(diameter / 2.0);
    StateStyles::new(move |state| {
        let appearance = InteractionAppearance::default();
        if state.pointer.is_hovered() {
            appearance.material(button(diameter), round)
        } else {
            appearance
        }
    })
    .motion(opening_motion())
}

#[must_use]
pub fn hovered_close_button(diameter: Dp) -> Material {
    Material::new(Color::rgb(0xe0_44_3e))
        .shading(vertical_shading(
            diameter,
            &[
                ColorStop::new(0.0, Color::rgb(0xff_7a_7a)),
                ColorStop::new(1.0, Color::rgb(0xe0_44_3e)),
            ],
        ))
        .shadow(BAR_RIM)
        .shadow(constant!(Shadow::new(
            Color::rgba(0xff_50_50, 0x8c),
            Dp::new(14.0),
            Point::new(Dp::ZERO, Dp::ZERO),
        )))
}

#[must_use]
pub fn card(height: Dp) -> Material {
    Material::new(Color::WHITE.with_alpha(0.04))
        .shading(vertical_shading(
            height,
            &[
                ColorStop::new(0.0, Color::WHITE.with_alpha(0.14)),
                ColorStop::new(1.0, Color::WHITE.with_alpha(0.04)),
            ],
        ))
        .border(Stroke::solid(Color::WHITE.with_alpha(0.08), HAIRLINE))
        .shadow(CARD_RIM)
}

#[must_use]
pub fn field() -> Material {
    Material::new(SHADOW_BLACK.with_alpha(0.25))
        .border(Stroke::solid(Color::WHITE.with_alpha(0.12), HAIRLINE))
        .shadow(
            constant!(Shadow::new(
                SHADOW_BLACK.with_alpha(0.35),
                Dp::new(2.0),
                Point::new(Dp::ZERO, Dp::new(1.0)),
            ))
            .inset(true),
        )
}

#[must_use]
pub fn lit(height: Dp) -> Material {
    Material::new(Color::rgb(0xc2_d5_e3))
        .shading(vertical_shading(
            height,
            &[
                ColorStop::new(0.0, Color::rgb(0xd9_e8_f3)),
                ColorStop::new(1.0, Color::rgb(0xa9_c4_d8)),
            ],
        ))
        .shadow(LIT_RIM)
}

#[must_use]
pub fn avatar(diameter: Dp) -> Material {
    let diagonal = GradientKind::Linear {
        from: Point::new(Dp::ZERO, Dp::ZERO),
        to: Point::new(diameter, diameter),
    };
    let stops = [
        ColorStop::new(0.0, Color::rgb(0x00_94_c9)),
        ColorStop::new(1.0, Color::rgb(0x50_40_a8)),
    ];
    Material::new(Color::rgb(0x28_6a_b8))
        .shading(Gradient::new(diagonal, stops))
        .shadow(BUTTON_RIM)
        .shadow(constant!(Shadow::new(
            SHADOW_BLACK.with_alpha(0.35),
            Dp::new(30.0),
            Point::new(Dp::ZERO, Dp::new(10.0)),
        )))
}

#[must_use]
pub fn bottom_fade(height: Dp) -> Gradient {
    vertical_shading(
        height,
        &[
            ColorStop::new(0.0, LIST_FADE.with_alpha(0.0)),
            ColorStop::new(1.0, LIST_FADE.with_alpha(0.55)),
        ],
    )
}

fn vertical_shading(height: Dp, stops: &[ColorStop]) -> Gradient {
    let kind = GradientKind::Linear {
        from: Point::new(Dp::ZERO, Dp::ZERO),
        to: Point::new(Dp::ZERO, height),
    };
    Gradient::new(kind, stops)
}
