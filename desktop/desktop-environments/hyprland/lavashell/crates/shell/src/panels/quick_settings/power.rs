// SPDX-License-Identifier: GPL-3.0-only
use crate::actions::Actions;
use crate::icons;
use crate::window_commands::WindowCommand;
use hyprland_glass::{self as glass, tint, type_size};
use hyprland_shell_data::power::PowerCommand;
use lavashell::prelude::*;

const HEIGHT: Dp = Dp::new(48.0);
const LEFT_PADDING: Dp = Dp::new(12.0);
const GAP: Dp = Dp::new(8.0);
const BUTTON: Dp = Dp::new(40.0);
const ICON: Dp = Dp::new(18.0);
const TITLE: &str = "Power";

pub fn compose(ui: &mut Ui, actions: &Actions) {
    let strip = Modifier::new()
        .fill_max_width()
        .height(HEIGHT)
        .insets(Insets {
            left: LEFT_PADDING,
            ..Insets::default()
        })
        .gap(GAP)
        .align_items(Align::Center);
    ui.row(strip, |ui| {
        let title = Modifier::new()
            .weight(1.0)
            .font_size(type_size::BODY)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(tint::TEXT);
        ui.text(TITLE, title);
        let logging_out = actions.clone();
        compose_button(ui, icons::log_out(), "Log out", tint::TEXT, move || {
            logging_out.window(WindowCommand::LogOut);
        });
        let rebooting = actions.clone();
        compose_button(ui, icons::reboot(), "Reboot", tint::TEXT, move || {
            rebooting.power(PowerCommand::Reboot);
        });
        let powering_off = actions.clone();
        compose_button(ui, icons::power_off(), "Power off", tint::RED, move || {
            powering_off.power(PowerCommand::PowerOff);
        });
    });
}

fn compose_button(
    ui: &mut Ui,
    icon: &'static Icon,
    name: &'static str,
    ink: Color,
    press: impl FnMut() + 'static,
) {
    let circle = Modifier::new()
        .material(glass::button(BUTTON), Corners::all(BUTTON / 2.0))
        .padding((BUTTON - ICON) / 2.0)
        .accessible_name(name)
        .color(ink);
    let options = IconOptions {
        size: Some(ICON),
        ..IconOptions::default()
    };
    ui.icon_button(icon, options, circle, press);
}
