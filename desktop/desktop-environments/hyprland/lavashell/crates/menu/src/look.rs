// SPDX-License-Identifier: GPL-3.0-only
use hyprland_glass::{self as glass, type_size};
use lavashell::prelude::*;

const ROUNDING: Dp = Dp::new(12.0);
const INSET: Dp = Dp::new(6.0);
const MIN_WIDTH: Dp = Dp::new(180.0);
const ROW_PADDING: Dp = Dp::new(10.0);
pub const ROW_HEIGHT: Dp = Dp::new(28.0);

pub fn panel() -> Modifier {
    Modifier::new()
        .min_size(MIN_WIDTH, Dp::ZERO)
        .material(
            glass::bar(WindowActivation::Active, ROW_HEIGHT),
            Corners::all(ROUNDING),
        )
        .padding(INSET)
}

pub fn pressable_row() -> Modifier {
    Modifier::new()
        .fill_max_width()
        .state_styles(glass::hover_button(ROW_HEIGHT))
}

pub fn row_content(nesting: Dp) -> Modifier {
    Modifier::new()
        .fill_max_width()
        .height(ROW_HEIGHT)
        .align_items(Align::Center)
        .insets(Insets {
            left: ROW_PADDING + nesting,
            right: ROW_PADDING,
            ..Insets::default()
        })
}

pub fn label(ink: Color) -> Modifier {
    Modifier::new()
        .weight(1.0)
        .max_lines(1)
        .font_size(type_size::BODY)
        .color(ink)
}
