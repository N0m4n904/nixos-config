// SPDX-License-Identifier: GPL-3.0-only
use crate::{NotifyingApp, copy, icons};
use hyprland_glass::{self as glass, tint};
use lavashell::prelude::*;

const HEIGHT: Dp = Dp::new(92.0);
const PADDING: Dp = Dp::new(34.0);
const BELL: Dp = Dp::new(30.0);
const ICON: Dp = Dp::new(46.0);
const ICON_TO_NAME: Dp = Dp::new(14.0);
const NAME_SIZE: Sp = Sp::new(25.0);
const COUNT_HEIGHT: Dp = Dp::new(38.0);
const COUNT_PADDING: Dp = Dp::new(10.0);
const COUNT_SIZE: Sp = Sp::new(21.0);
const COUNT_FILL: Color = Color::rgba(0xff_ff_ff, 0x29);

pub fn compose(ui: &mut Ui, apps: &State<Vec<NotifyingApp>>, gap_above: Dp) -> bool {
    let apps = apps.get();
    if apps.is_empty() {
        return false;
    }
    ui.spacer(Dp::ZERO, gap_above, Modifier::new());
    let pill = Modifier::new()
        .height(HEIGHT)
        .material(glass::card(HEIGHT), Corners::all(HEIGHT / 2.0))
        .padding_xy(PADDING, Dp::ZERO)
        .gap(PADDING)
        .align_items(Align::Center)
        .accessible_name(copy::NOTIFICATIONS);
    ui.row(pill, |ui| {
        let options = IconOptions {
            size: Some(BELL),
            ..IconOptions::default()
        };
        ui.icon(
            icons::bell(),
            options,
            Modifier::new().color(tint::SECONDARY),
        );
        for app in &apps {
            compose_app(ui, app);
        }
    });
    true
}

fn compose_app(ui: &mut Ui, app: &NotifyingApp) {
    let entry = Modifier::new().gap(ICON_TO_NAME).align_items(Align::Center);
    ui.row(entry, |ui| {
        if let Some(icon) = &app.icon {
            let fit = ImageFit::Contain(ImagePlacement::default());
            ui.image(icon.clone(), Size::new(ICON, ICON), fit, Modifier::new());
        }
        let name = Modifier::new()
            .max_lines(1)
            .font_size(NAME_SIZE)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(tint::TEXT);
        ui.text(app.name.as_str(), name);
        let round = Corners::all(COUNT_HEIGHT / 2.0);
        let badge = Modifier::new()
            .height(COUNT_HEIGHT)
            .min_size(COUNT_HEIGHT, COUNT_HEIGHT)
            .material(glass::button(COUNT_HEIGHT), round)
            .clip(round)
            .background(COUNT_FILL)
            .padding_xy(COUNT_PADDING, Dp::ZERO)
            .align_items(Align::Center);
        let count = Modifier::new()
            .font_size(COUNT_SIZE)
            .font_weight(FontWeight::BOLD)
            .color(tint::TEXT);
        ui.row(badge, |ui| ui.text(app.count.to_string(), count));
    });
}
