// SPDX-License-Identifier: GPL-3.0-only
use hyprland_glass::tint;
use hyprland_shell_data::battery::Battery;
use hyprland_shell_data::quantity::Celsius;
use lavashell::prelude::Color;

const CPU_HOT: Celsius = Celsius::from_millidegrees(80_000);
const CPU_CRITICAL: Celsius = Celsius::from_millidegrees(90_000);
const GPU_HOT: Celsius = Celsius::from_millidegrees(90_000);
const GPU_CRITICAL: Celsius = Celsius::from_millidegrees(100_000);
const BATTERY_LOW_PERCENT: f64 = 30.0;
const BATTERY_CRITICAL_PERCENT: f64 = 10.0;

pub fn cpu_temperature(temperature: Celsius) -> Color {
    heat(temperature, CPU_HOT, CPU_CRITICAL)
}

pub fn gpu_temperature(temperature: Celsius) -> Color {
    heat(temperature, GPU_HOT, GPU_CRITICAL)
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

fn heat(temperature: Celsius, hot: Celsius, critical: Celsius) -> Color {
    if temperature >= critical {
        tint::RED
    } else if temperature >= hot {
        tint::AMBER
    } else {
        tint::TEXT
    }
}
