// SPDX-License-Identifier: GPL-3.0-only
use super::GAP;
use crate::format;
use hyprland_glass::{tint, type_size};
use jiff::ZonedDateTime;
use lavashell::prelude::{Align, FontWeight, Modifier, State, Ui, UiExt};

pub fn compose(ui: &mut Ui, now: &State<Option<ZonedDateTime>>) {
    let Some(now) = now.get() else {
        return;
    };
    let row = Modifier::new().gap(GAP).align_items(Align::Center);
    ui.row(row, |ui| {
        let time = Modifier::new()
            .font_size(type_size::BODY)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(tint::TEXT);
        ui.text(format::clock(&now), time);
        let date = Modifier::new()
            .font_size(type_size::CAPTION)
            .color(tint::MUTED);
        ui.text(format::date(&now), date);
    });
}
