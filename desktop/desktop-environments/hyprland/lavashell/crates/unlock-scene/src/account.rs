// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::writing::Writing;
use hyprland_glass::{self as glass, tint};
use hyprland_glass_text::{GlassStyle, SMALL_LETTERS_INK};
use lavashell::prelude::*;

const AVATAR: Dp = Dp::new(64.0);
const INITIAL_SIZE: Sp = Sp::new(28.0);
const NAME_HEIGHT: Dp = Dp::new(36.0);
const NAME_BASELINE: Dp = Dp::new(94.0);
const NAME: GlassStyle = GlassStyle {
    size: Dp::new(20.0),
    weight: FontWeight::BOLD,
    tracking: Em::ZERO,
    ink: tint::TEXT,
    ink_share: SMALL_LETTERS_INK,
};

pub fn compose(ui: &mut Ui, display_name: &str) {
    ui.column(Modifier::new().align_items(Align::Center), |ui| {
        let avatar = Modifier::new()
            .size(AVATAR, AVATAR)
            .material(glass::avatar(AVATAR), Corners::all(AVATAR / 2.0))
            .align_items(Align::Center);
        ui.row(avatar, |ui| {
            let beside = Modifier::new().weight(1.0);
            ui.spacer(Dp::ZERO, Dp::ZERO, beside.clone());
            let initial = Modifier::new()
                .font_size(INITIAL_SIZE)
                .font_weight(FontWeight::BOLD)
                .color(tint::TEXT);
            ui.text(initial_of(display_name), initial);
            ui.spacer(Dp::ZERO, Dp::ZERO, beside);
        });
        ui.spacer(Dp::ZERO, NAME_HEIGHT, Modifier::new());
    });
}

pub fn write_name(ui: &mut Ui, display_name: &str, below_column_top: Dp, writing: &Writing<'_>) {
    let baseline = below_column_top + NAME_BASELINE;
    writing.write(ui, "name", display_name.to_owned(), NAME, baseline);
}

fn initial_of(display_name: &str) -> String {
    display_name
        .chars()
        .take(1)
        .flat_map(char::to_uppercase)
        .collect()
}
