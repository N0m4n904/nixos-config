// SPDX-License-Identifier: GPL-3.0-only
use hyprland_glass::tint;
use jiff::ZonedDateTime;
use lavashell::prelude::*;

const DATE: &str = "%A, %-d %B";
const TIME: &str = "%H:%M";
const DATE_SIZE: Sp = Sp::new(38.0);
const TIME_SIZE: Sp = Sp::new(240.0);
const TIME_TRACKING: Em = Em::new(-0.025);
const DATE_TO_TIME: Dp = Dp::new(4.0);

pub fn compose(ui: &mut Ui, clock: &State<Option<ZonedDateTime>>) {
    let Some(now) = clock.get() else {
        return;
    };
    let lines = Modifier::new().align_items(Align::Center).gap(DATE_TO_TIME);
    ui.column(lines, |ui| {
        let date = Modifier::new()
            .font_size(DATE_SIZE)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(tint::SECONDARY);
        ui.text(now.strftime(DATE).to_string(), date);
        let style = TextStyle {
            letter_spacing: TIME_TRACKING,
            ..ui.local(&TEXT_STYLE)
        };
        let time = Modifier::new()
            .text_style(style)
            .font_size(TIME_SIZE)
            .font_weight(FontWeight::BOLD)
            .color(tint::TEXT);
        ui.text(now.strftime(TIME).to_string(), time);
    });
}
