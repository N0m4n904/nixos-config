// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use hyprland_glass::{self as glass, tint};
use lavashell::prelude::*;

const AVATAR: Dp = Dp::new(96.0);
const INITIAL_SIZE: Sp = Sp::new(44.0);
const NAME_SIZE: Sp = Sp::new(32.0);
const AVATAR_TO_NAME: Dp = Dp::new(16.0);

pub fn compose(ui: &mut Ui, display_name: &str) {
    let block = Modifier::new()
        .align_items(Align::Center)
        .gap(AVATAR_TO_NAME);
    ui.column(block, |ui| {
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
        let name = Modifier::new()
            .max_lines(1)
            .font_size(NAME_SIZE)
            .font_weight(FontWeight::BOLD)
            .color(tint::TEXT);
        ui.text(display_name, name);
    });
}

fn initial_of(display_name: &str) -> String {
    display_name
        .chars()
        .take(1)
        .flat_map(char::to_uppercase)
        .collect()
}
