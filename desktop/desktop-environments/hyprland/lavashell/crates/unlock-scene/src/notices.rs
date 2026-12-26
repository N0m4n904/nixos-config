// SPDX-License-Identifier: GPL-3.0-only
use crate::{NotifyingApp, copy, icons, pane};
use hyprland_glass::{self as glass, PaneTint, tint};
use lavashell::prelude::*;

const HEIGHT: Dp = Dp::new(56.0);
const PADDING: Dp = Dp::new(20.0);
const BELL: Dp = Dp::new(18.0);
const ICON: Dp = Dp::new(28.0);
const ICON_TO_NAME: Dp = Dp::new(8.0);
const NAME_SIZE: Sp = Sp::new(15.0);
const COUNT_HEIGHT: Dp = Dp::new(24.0);
const COUNT_PADDING: Dp = Dp::new(6.0);
const COUNT_SIZE: Sp = Sp::new(13.0);

pub fn compose(ui: &mut Ui, apps: &State<Vec<NotifyingApp>>, gap_above: Dp) -> bool {
    let apps = apps.get();
    if apps.is_empty() {
        return false;
    }
    ui.spacer(Dp::ZERO, gap_above, Modifier::new());
    let pill = pane::pill(ui, HEIGHT, PaneTint::Clear)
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
            Modifier::new().color(tint::SECONDARY_ON_PANE),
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
            .material(glass::button_on_pane(COUNT_HEIGHT), round)
            .clip(round)
            .padding_xy(COUNT_PADDING, Dp::ZERO)
            .align_items(Align::Center);
        let count = Modifier::new()
            .font_size(COUNT_SIZE)
            .font_weight(FontWeight::BOLD)
            .color(tint::TEXT);
        ui.column(badge, |ui| {
            let around = Modifier::new().weight(1.0);
            ui.spacer(Dp::ZERO, Dp::ZERO, around.clone());
            ui.text(app.count.to_string(), count);
            ui.spacer(Dp::ZERO, Dp::ZERO, around);
        });
    });
}
