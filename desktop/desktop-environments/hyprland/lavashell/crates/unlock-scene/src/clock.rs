// SPDX-License-Identifier: GPL-3.0-only
use crate::writing::Writing;
use hyprland_glass::tint;
use hyprland_glass_text::{GlassStyle, LARGE_LETTERS_INK, SMALL_LETTERS_INK};
use jiff::ZonedDateTime;
use lavashell::prelude::*;

const DATE_FORMAT: &str = "%A, %-d %B";
const TIME_FORMAT: &str = "%H:%M";
pub const HEIGHT: Dp = Dp::new(256.0);
const DATE_BASELINE: Dp = Dp::new(26.0);
const TIME_BASELINE: Dp = Dp::new(218.0);
const DATE: GlassStyle = GlassStyle {
    size: Dp::new(26.0),
    weight: FontWeight::SEMI_BOLD,
    tracking: Em::ZERO,
    ink: tint::TEXT,
    ink_share: SMALL_LETTERS_INK,
};
const TIME: GlassStyle = GlassStyle {
    size: Dp::new(200.0),
    weight: FontWeight::BOLD,
    tracking: Em::new(-0.03),
    ink: tint::TEXT,
    ink_share: LARGE_LETTERS_INK,
};

pub fn write(ui: &mut Ui, clock: &State<Option<ZonedDateTime>>, writing: &Writing<'_>) {
    let Some(now) = clock.get() else {
        return;
    };
    let text = |format| now.strftime(format).to_string();
    writing.write(ui, "date", text(DATE_FORMAT), DATE, DATE_BASELINE);
    writing.write(ui, "time", text(TIME_FORMAT), TIME, TIME_BASELINE);
}
