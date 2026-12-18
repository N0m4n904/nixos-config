// SPDX-License-Identifier: GPL-3.0-only
use hyprland_glass::{self as glass, tint, type_size};
use lavashell::prelude::*;

const HEIGHT: Dp = Dp::new(64.0);
const ROUNDING: Dp = Dp::new(20.0);
const ICON_DIAMETER: Dp = Dp::new(40.0);
const ICON: Dp = Dp::new(20.0);
const GAP: Dp = Dp::new(10.0);
const LEFT_PADDING: Dp = Dp::new(12.0);
const RIGHT_PADDING: Dp = Dp::new(14.0);

pub struct Tile {
    pub icon: &'static Icon,
    pub label: &'static str,
    pub subtitle: String,
    pub lit: bool,
    pub available: bool,
}

pub enum IconPress {
    Switches(Box<dyn FnMut()>),
    Nothing,
}

pub fn compose(
    ui: &mut Ui,
    tile: &Tile,
    modifier: Modifier,
    icon_press: IconPress,
    open: impl FnMut() + 'static,
) {
    let ink = if tile.available {
        tint::TEXT
    } else {
        tint::MUTED
    };
    let card = Modifier::new()
        .height(HEIGHT)
        .material(glass::card(HEIGHT), Corners::all(ROUNDING))
        .insets(Insets {
            left: LEFT_PADDING,
            right: RIGHT_PADDING,
            ..Insets::default()
        })
        .gap(GAP)
        .align_items(Align::Center)
        .then(modifier);
    ui.row(card, |ui| {
        compose_icon(ui, tile, icon_press);
        let opener = Modifier::new()
            .weight(1.0)
            .accessible_name(tile.label)
            .enabled(tile.available);
        ui.button(opener, open, |ui| {
            ui.column(Modifier::new().fill_max_width(), |ui| {
                let label = Modifier::new()
                    .max_lines(1)
                    .font_size(type_size::BODY)
                    .font_weight(FontWeight::SEMI_BOLD)
                    .color(ink);
                ui.text(tile.label, label);
                let subtitle = Modifier::new()
                    .max_lines(1)
                    .font_size(type_size::CAPTION)
                    .color(tint::SECONDARY);
                ui.text(tile.subtitle.clone(), subtitle);
            });
        });
    });
}

fn compose_icon(ui: &mut Ui, tile: &Tile, press: IconPress) {
    let (material, ink) = if tile.lit && tile.available {
        (glass::lit(ICON_DIAMETER), tint::ON_LIT)
    } else {
        (glass::button(ICON_DIAMETER), tint::TEXT)
    };
    let circle = Modifier::new()
        .material(material, Corners::all(ICON_DIAMETER / 2.0))
        .padding((ICON_DIAMETER - ICON) / 2.0)
        .color(ink);
    let options = IconOptions {
        size: Some(ICON),
        ..IconOptions::default()
    };
    match press {
        IconPress::Switches(switch) => {
            let switch_button = circle.accessible_name(tile.label).enabled(tile.available);
            ui.icon_button(tile.icon, options, switch_button, switch);
        }
        IconPress::Nothing => ui.icon(tile.icon, options, circle),
    }
}
