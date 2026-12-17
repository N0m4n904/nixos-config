// SPDX-License-Identifier: GPL-3.0-only
use hyprland_glass::type_size;
use lavashell::prelude::*;

const ICON_SIZE: Dp = Dp::new(15.0);
const ICON_TO_VALUE: Dp = Dp::new(2.0);

pub fn compose(ui: &mut Ui, icon: &'static Icon, value: String, tint: Color) {
    let row = Modifier::new()
        .gap(ICON_TO_VALUE)
        .align_items(Align::Center);
    ui.row(row, |ui| {
        let options = IconOptions {
            size: Some(ICON_SIZE),
            ..IconOptions::default()
        };
        ui.icon(icon, options, Modifier::new().color(tint));
        ui.text(
            value,
            Modifier::new().font_size(type_size::BODY).color(tint),
        );
    });
}
