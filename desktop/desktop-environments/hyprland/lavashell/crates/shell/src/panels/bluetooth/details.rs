// SPDX-License-Identifier: GPL-3.0-only
use super::{PageContext, labels};
use crate::panels::page_parts::{self as parts, Fact, Pill, PillLook};
use hyprland_glass::tint;
use hyprland_shell_data::bluetooth::{BluetoothCommand, Device, DeviceId, DeviceState};
use lavashell::prelude::*;

const TRUSTED: &str = "Trusted";
const WAKE_ALLOWED: &str = "Wake Allowed";
const BLOCKED: &str = "Blocked";
const DISCONNECT: &str = "Disconnect";
const FORGET: &str = "Forget Device";

pub fn compose(ui: &mut Ui, device: &Device, context: &PageContext<'_>) {
    parts::compose_page_header(ui, &device.name, None, context.back());
    parts::compose_facts(ui, &facts(device), &[]);
    compose_switches(ui, device, context);
    if device.state.is_connected() {
        let disconnect = Pill {
            label: DISCONNECT,
            look: PillLook::Lit,
            enabled: device.state == DeviceState::Connected,
        };
        let command = BluetoothCommand::Disconnect {
            device: device.id.clone(),
        };
        parts::compose_pill_button(ui, &disconnect, context.command_then_back(command));
    }
    if device.paired {
        let forget = Pill {
            label: FORGET,
            look: PillLook::Plain(tint::TEXT),
            enabled: true,
        };
        let command = BluetoothCommand::Forget {
            device: device.id.clone(),
        };
        parts::compose_pill_button(ui, &forget, context.command_then_back(command));
    }
}

fn facts(device: &Device) -> Vec<Fact> {
    let fact = |label, value: String| Fact {
        label,
        value,
        ink: tint::TEXT,
    };
    let status = Fact {
        label: "Status",
        value: labels::connection_status(device.state).to_owned(),
        ink: if device.state == DeviceState::Connected {
            tint::GOOD
        } else {
            tint::MUTED
        },
    };
    let battery = device.battery.map(|level| {
        let shown = labels::battery(level, tint::TEXT);
        Fact {
            label: "Battery",
            value: shown.text,
            ink: shown.ink,
        }
    });
    [
        Some(status),
        Some(fact("Name", device.name.clone())),
        (device.device_name.clone())
            .filter(|name| *name != device.name)
            .map(|name| fact("Device Name", name)),
        Some(fact("Address", device.address.clone())),
        device.icon.clone().map(|icon| fact("Type", icon)),
        Some(fact("Paired", labels::yes_or_no(device.paired).to_owned())),
        device
            .bonded
            .then(|| fact("Bonded", labels::yes_or_no(true).to_owned())),
        battery,
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn compose_switches(ui: &mut Ui, device: &Device, context: &PageContext<'_>) {
    let switches = device.switches;
    compose_switch(
        ui,
        device,
        context,
        TRUSTED,
        switches.trusted,
        |device, trusted| BluetoothCommand::Trusted { device, trusted },
    );
    let allowed = switches.wake_allowed;
    compose_switch(
        ui,
        device,
        context,
        WAKE_ALLOWED,
        allowed,
        |device, allowed| BluetoothCommand::WakeAllowed { device, allowed },
    );
    compose_switch(
        ui,
        device,
        context,
        BLOCKED,
        switches.blocked,
        |device, blocked| BluetoothCommand::Blocked { device, blocked },
    );
}

fn compose_switch(
    ui: &mut Ui,
    device: &Device,
    context: &PageContext<'_>,
    label: &str,
    on: bool,
    command: fn(DeviceId, bool) -> BluetoothCommand,
) {
    let (actions, id) = (context.actions.clone(), device.id.clone());
    parts::compose_switch(ui, label, on, move |value| {
        actions.bluetooth(command(id.clone(), value));
    });
}
