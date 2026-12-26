// SPDX-License-Identifier: GPL-3.0-only
use hyprland_glass::tint;
use hyprland_shell_data::battery::Battery;
use hyprland_shell_data::vitals::Heat;
use lavashell::prelude::Color;

const BATTERY_LOW_PERCENT: f64 = 30.0;
const BATTERY_CRITICAL_PERCENT: f64 = 10.0;

pub fn heat(heat: Heat) -> Color {
    match heat {
        Heat::Usual => tint::TEXT,
        Heat::Hot => tint::AMBER,
        Heat::Critical => tint::RED,
    }
}

pub fn battery(battery: Battery) -> Color {
    let level = battery.level.value();
    if battery.state.on_power() {
        tint::TEXT
    } else if level <= BATTERY_CRITICAL_PERCENT {
        tint::RED
    } else if level <= BATTERY_LOW_PERCENT {
        tint::AMBER
    } else {
        tint::TEXT
    }
}
