// SPDX-License-Identifier: GPL-3.0-only
use crate::{Login, copy, icons};
use hyprland_glass::{self as glass, tint};
use hyprland_shell_data::power::PowerCommand;
use lavashell::prelude::*;

const HEIGHT: Dp = Dp::new(60.0);
const PADDING: Dp = Dp::new(24.0);
const ICON: Dp = Dp::new(26.0);
const ICON_TO_LABEL: Dp = Dp::new(12.0);
const LABEL_SIZE: Sp = Sp::new(22.0);
const BUTTON_GAP: Dp = Dp::new(14.0);
const FROM_EDGE: Insets = Insets {
    left: Dp::ZERO,
    top: Dp::ZERO,
    right: Dp::new(52.0),
    bottom: Dp::new(48.0),
};

#[derive(Clone, Copy)]
struct PowerButton {
    icon: &'static Icon,
    label: &'static str,
    command: PowerCommand,
}

pub fn compose(ui: &mut Ui, login: &Login) {
    let corner = Modifier::new()
        .fill_max_width()
        .fill_max_height()
        .insets(FROM_EDGE)
        .align_items(Align::End);
    ui.column(corner, |ui| {
        ui.spacer(Dp::ZERO, Dp::ZERO, Modifier::new().weight(1.0));
        ui.row(Modifier::new().gap(BUTTON_GAP), |ui| {
            let buttons = [
                PowerButton {
                    icon: icons::restart(),
                    label: copy::RESTART,
                    command: PowerCommand::Reboot,
                },
                PowerButton {
                    icon: icons::shut_down(),
                    label: copy::SHUT_DOWN,
                    command: PowerCommand::PowerOff,
                },
            ];
            for button in buttons {
                compose_button(ui, login, button);
            }
        });
    });
}

fn compose_button(ui: &mut Ui, login: &Login, button: PowerButton) {
    let control_power = login.control_power.clone();
    let command = button.command;
    let pill = Modifier::new()
        .height(HEIGHT)
        .material(glass::button(HEIGHT), Corners::all(HEIGHT / 2.0))
        .padding_xy(PADDING, Dp::ZERO)
        .gap(ICON_TO_LABEL)
        .align_items(Align::Center)
        .accessible_name(button.label)
        .on_activate(move |_| control_power(command));
    ui.row(pill, |ui| {
        let options = IconOptions {
            size: Some(ICON),
            ..IconOptions::default()
        };
        ui.icon(button.icon, options, Modifier::new().color(tint::TEXT));
        let label = Modifier::new().font_size(LABEL_SIZE).color(tint::TEXT);
        ui.text(button.label, label);
    });
}
