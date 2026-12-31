// SPDX-License-Identifier: GPL-3.0-only
use hyprland_shell_data::battery::Battery;
use hyprland_shell_data::bluetooth::{BluetoothSummary, DeviceKind};
use hyprland_shell_data::media::{LoopStatus, Playback};
use hyprland_shell_data::quantity::Percent;
use hyprland_shell_data::volume::Volume;
use lavashell::prelude::Icon;
use lavashell_lucide as lucide;

const BATTERY_FULL_PERCENT: f64 = 75.0;
const BATTERY_MEDIUM_PERCENT: f64 = 45.0;
const BATTERY_LOW_PERCENT: f64 = 10.0;
const VOLUME_LOUD_PERCENT: f64 = 50.0;
const SIGNAL_STRONG_PERCENT: f64 = 70.0;
const SIGNAL_FAIR_PERCENT: f64 = 40.0;

pub fn cpu_temperature() -> &'static Icon {
    loaded(&lucide::THERMOMETER)
}

pub fn gpu_temperature() -> &'static Icon {
    loaded(&lucide::FLAME)
}

pub fn memory() -> &'static Icon {
    loaded(&lucide::MEMORY_STICK)
}

pub fn frequency() -> &'static Icon {
    loaded(&lucide::GAUGE)
}

pub fn downstream() -> &'static Icon {
    loaded(&lucide::ARROW_DOWN)
}

pub fn upstream() -> &'static Icon {
    loaded(&lucide::ARROW_UP)
}

pub fn clipboard() -> &'static Icon {
    loaded(&lucide::CLIPBOARD)
}

pub fn picture() -> &'static Icon {
    loaded(&lucide::IMAGE)
}

pub fn launcher() -> &'static Icon {
    loaded(&lucide::LAYOUT_GRID)
}

pub fn search() -> &'static Icon {
    loaded(&lucide::SEARCH)
}

pub fn more() -> &'static Icon {
    loaded(&lucide::ELLIPSIS)
}

pub fn previous() -> &'static Icon {
    loaded(&lucide::SKIP_BACK)
}

pub fn next() -> &'static Icon {
    loaded(&lucide::SKIP_FORWARD)
}

pub fn submenu() -> &'static Icon {
    loaded(&lucide::CHEVRON_RIGHT)
}

pub fn checked() -> &'static Icon {
    loaded(&lucide::CHECK)
}

pub fn chosen() -> &'static Icon {
    loaded(&lucide::DOT)
}

pub fn playback(playback: Playback) -> &'static Icon {
    match playback {
        Playback::Playing => loaded(&lucide::PAUSE),
        Playback::Paused | Playback::Stopped => loaded(&lucide::PLAY),
    }
}

pub fn loop_status(status: LoopStatus) -> &'static Icon {
    match status {
        LoopStatus::Track => loaded(&lucide::REPEAT_1),
        LoopStatus::None | LoopStatus::Playlist => loaded(&lucide::REPEAT),
    }
}

pub fn shuffle() -> &'static Icon {
    loaded(&lucide::SHUFFLE)
}

pub fn bluetooth(summary: &BluetoothSummary) -> &'static Icon {
    match summary {
        BluetoothSummary::Connected { .. } => loaded(&lucide::BLUETOOTH_CONNECTED),
        BluetoothSummary::On => loaded(&lucide::BLUETOOTH),
        BluetoothSummary::Off | BluetoothSummary::NoAdapter => loaded(&lucide::BLUETOOTH_OFF),
    }
}

pub fn bluetooth_adapter(powered: bool) -> &'static Icon {
    if powered {
        loaded(&lucide::BLUETOOTH)
    } else {
        loaded(&lucide::BLUETOOTH_OFF)
    }
}

pub fn bluetooth_device(kind: DeviceKind) -> &'static Icon {
    match kind {
        DeviceKind::Headphones => loaded(&lucide::HEADPHONES),
        DeviceKind::Speaker => loaded(&lucide::SPEAKER),
        DeviceKind::Keyboard => loaded(&lucide::KEYBOARD),
        DeviceKind::Mouse => loaded(&lucide::MOUSE),
        DeviceKind::GameController => loaded(&lucide::GAMEPAD_2),
        DeviceKind::Phone => loaded(&lucide::SMARTPHONE),
        DeviceKind::Computer => loaded(&lucide::LAPTOP),
        DeviceKind::Other => loaded(&lucide::BLUETOOTH),
    }
}

pub fn paired() -> &'static Icon {
    loaded(&lucide::LINK)
}

pub fn network(connected: bool) -> &'static Icon {
    if connected {
        loaded(&lucide::NETWORK)
    } else {
        loaded(&lucide::GLOBE_OFF)
    }
}

pub fn wifi(enabled: bool) -> &'static Icon {
    if enabled {
        loaded(&lucide::WIFI)
    } else {
        loaded(&lucide::WIFI_OFF)
    }
}

pub fn ethernet() -> &'static Icon {
    loaded(&lucide::ETHERNET_PORT)
}

pub fn wifi_signal(signal: Option<Percent>) -> &'static Icon {
    match signal.map(Percent::value) {
        Some(level) if level >= SIGNAL_STRONG_PERCENT => loaded(&lucide::WIFI),
        Some(level) if level >= SIGNAL_FAIR_PERCENT => loaded(&lucide::WIFI_HIGH),
        Some(_) | None => loaded(&lucide::WIFI_LOW),
    }
}

pub fn back() -> &'static Icon {
    loaded(&lucide::CHEVRON_LEFT)
}

pub fn default_route() -> &'static Icon {
    loaded(&lucide::DIAMOND)
}

pub fn scan() -> &'static Icon {
    loaded(&lucide::REFRESH_CW)
}

pub fn routes() -> &'static Icon {
    loaded(&lucide::CORNER_DOWN_RIGHT)
}

pub fn log_out() -> &'static Icon {
    loaded(&lucide::LOG_OUT)
}

pub fn reboot() -> &'static Icon {
    loaded(&lucide::ROTATE_CW)
}

pub fn power_off() -> &'static Icon {
    loaded(&lucide::POWER)
}

pub fn audio_output(default: bool) -> &'static Icon {
    if default {
        loaded(&lucide::SPEAKER)
    } else {
        loaded(&lucide::HEADPHONES)
    }
}

pub fn expander(expanded: bool) -> &'static Icon {
    if expanded {
        loaded(&lucide::CHEVRON_UP)
    } else {
        loaded(&lucide::CHEVRON_DOWN)
    }
}

pub fn close() -> &'static Icon {
    loaded(&lucide::X)
}

pub fn send_back() -> &'static Icon {
    loaded(&lucide::X)
}

pub fn app_audio(muted: bool) -> &'static Icon {
    if muted {
        loaded(&lucide::VOLUME_X)
    } else {
        loud_volume()
    }
}

pub fn loud_volume() -> &'static Icon {
    loaded(&lucide::VOLUME_2)
}

pub fn volume(volume: Option<Volume>) -> &'static Icon {
    match volume {
        Some(volume) if volume.muted => loaded(&lucide::VOLUME_X),
        Some(volume) if volume.percent() >= VOLUME_LOUD_PERCENT => loud_volume(),
        Some(volume) if volume.percent() > 0.0 => loaded(&lucide::VOLUME_1),
        Some(_) | None => loaded(&lucide::VOLUME),
    }
}

pub fn battery(battery: Battery) -> &'static Icon {
    let level = battery.level.value();
    if battery.state.on_power() {
        loaded(&lucide::BATTERY_CHARGING)
    } else if level >= BATTERY_FULL_PERCENT {
        loaded(&lucide::BATTERY_FULL)
    } else if level >= BATTERY_MEDIUM_PERCENT {
        loaded(&lucide::BATTERY_MEDIUM)
    } else if level >= BATTERY_LOW_PERCENT {
        loaded(&lucide::BATTERY_LOW)
    } else {
        loaded(&lucide::BATTERY_WARNING)
    }
}

fn loaded(icon: &'static lucide::EncodedIcon) -> &'static Icon {
    let Ok(icon) = icon.icon();
    icon
}
