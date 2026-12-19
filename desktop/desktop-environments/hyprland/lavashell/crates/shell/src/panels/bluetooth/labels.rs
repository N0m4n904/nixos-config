// SPDX-License-Identifier: GPL-3.0-only
use crate::panels::page_parts::TintedText;
use hyprland_glass::tint;
use hyprland_shell_data::bluetooth::{DeviceFailure, DeviceState, PairingCode};
use hyprland_shell_data::quantity::Percent;
use lavashell::prelude::Color;

const BATTERY_LOW_PERCENT: f64 = 20.0;
const BATTERY_CRITICAL_PERCENT: f64 = 10.0;

pub const fn device_state(state: DeviceState) -> &'static str {
    match state {
        DeviceState::Connected => "Connected",
        DeviceState::Connecting => "Connecting…",
        DeviceState::Disconnecting => "Disconnecting…",
        DeviceState::Pairing => "Pairing…",
        DeviceState::Paired => "Paired",
        DeviceState::Available => "Available",
    }
}

pub const fn connection_status(state: DeviceState) -> &'static str {
    match state {
        DeviceState::Connected | DeviceState::Connecting | DeviceState::Disconnecting => {
            device_state(state)
        }
        DeviceState::Pairing | DeviceState::Paired | DeviceState::Available => "Disconnected",
    }
}

pub const fn failure(failure: DeviceFailure) -> &'static str {
    match failure {
        DeviceFailure::PairingFailed => "Pairing failed. Ensure device is in pairing mode.",
        DeviceFailure::ConnectionFailed => "Connection failed. Try again.",
    }
}

pub const fn yes_or_no(yes: bool) -> &'static str {
    if yes { "Yes" } else { "No" }
}

pub fn battery(level: Percent, plain: Color) -> TintedText {
    let percent = level.value();
    let ink = if percent <= BATTERY_CRITICAL_PERCENT {
        tint::RED
    } else if percent <= BATTERY_LOW_PERCENT {
        tint::AMBER
    } else {
        plain
    };
    TintedText {
        text: format!("{percent:.0}%"),
        ink,
    }
}

pub fn code(code: PairingCode) -> String {
    let digits = code.digits();
    let (first, second) = digits.split_at(digits.len() / 2);
    format!("{first} {second}")
}

pub fn compare_question(device: &str) -> String {
    format!("Does {device} show this code?")
}

pub fn type_instruction(device: &str) -> String {
    format!("Type this code on {device}, then press Enter.")
}
