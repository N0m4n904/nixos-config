// SPDX-License-Identifier: GPL-3.0-only
use hyprland_shell_data::quantity::Fraction;
use lavashell::prelude::*;

const HEIGHT: Dp = Dp::new(6.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeterTone {
    Plain,
    Warning,
}

pub fn compose(ui: &mut Ui, corner: Point, width: Dp, filled: Option<(Fraction, MeterTone)>) {
    let round = Corners::all(HEIGHT / 2.0);
    let at = |width: Dp| Modifier::new().position(corner).size(width, HEIGHT);
    ui.column(at(width).material(track(), round), |_| {});
    if let Some((share, tone)) = filled {
        ui.column(
            at(width * share.unit()).material(filling(tone), round),
            |_| {},
        );
    }
}

fn track() -> Material {
    shaded([
        ColorStop::new(0.0, Color::rgba(0x00_00_00, 0x59)),
        ColorStop::new(0.35, Color::WHITE.with_alpha(0.045)),
        ColorStop::new(0.83, Color::WHITE.with_alpha(0.045)),
        ColorStop::new(0.84, Color::WHITE.with_alpha(0.2)),
    ])
}

fn filling(tone: MeterTone) -> Material {
    match tone {
        MeterTone::Plain => shaded([
            ColorStop::new(0.0, Color::WHITE),
            ColorStop::new(0.45, Color::WHITE.with_alpha(0.4)),
            ColorStop::new(1.0, Color::WHITE.with_alpha(0.7)),
        ]),
        MeterTone::Warning => shaded([
            ColorStop::new(0.0, Color::rgb(0xff_e0_8a)),
            ColorStop::new(1.0, Color::rgb(0xff_c1_07)),
        ]),
    }
}

fn shaded<const STOPS: usize>(stops: [ColorStop; STOPS]) -> Material {
    let down = GradientKind::Linear {
        from: Point::new(Dp::ZERO, Dp::ZERO),
        to: Point::new(Dp::ZERO, HEIGHT),
    };
    Material::new(Color::TRANSPARENT).shading(Gradient::new(down, stops))
}
