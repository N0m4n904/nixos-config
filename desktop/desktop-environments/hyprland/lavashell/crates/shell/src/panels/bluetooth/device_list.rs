// SPDX-License-Identifier: GPL-3.0-only
use super::{Page, PageContext, TITLE, labels};
use crate::icons;
use crate::panels::page_parts::{self as parts, GlassRow, RowEnd};
use hyprland_glass::tint;
use hyprland_shell_data::bluetooth::{Adapter, BluetoothCommand, Device, DeviceState};
use lavashell::prelude::*;

const ON: &str = "On";
const DISCOVERABLE: &str = "Discoverable";
const CONNECTED: &str = "Connected";
const PAIRED: &str = "Paired";
const AVAILABLE: &str = "Available";
const TURNED_OFF: &str = "Bluetooth is turned off";
const SCANNING: &str = "Scanning…";
const NO_DEVICES: &str = "No devices found";

pub fn compose(ui: &mut Ui, adapter: &Adapter, chosen: bool, context: &PageContext<'_>) {
    if chosen {
        parts::compose_page_header(ui, &adapter.name, None, context.back());
    } else {
        parts::compose_title(ui, TITLE);
    }
    compose_switches(ui, adapter, context);
    if !adapter.powered {
        parts::compose_note(ui, TURNED_OFF);
        return;
    }
    let groups = adapter.device_groups();
    if !groups.connected.is_empty() {
        parts::compose_section_label(ui, CONNECTED, |_| {});
        compose_rows(ui, &groups.connected, context);
    }
    let scan = |ui: &mut Ui| compose_scan(ui, adapter, context);
    if groups.paired.is_empty() {
        parts::compose_section_label(ui, AVAILABLE, scan);
    } else {
        parts::compose_section_label(ui, PAIRED, scan);
        compose_rows(ui, &groups.paired, context);
        if !groups.available.is_empty() {
            parts::compose_section_label(ui, AVAILABLE, |_| {});
        }
    }
    compose_rows(ui, &groups.available, context);
    if groups.is_empty() {
        let note = if adapter.discovering {
            SCANNING
        } else {
            NO_DEVICES
        };
        parts::compose_note(ui, note);
    }
}

fn compose_switches(ui: &mut Ui, adapter: &Adapter, context: &PageContext<'_>) {
    let (actions, id) = (context.actions.clone(), adapter.id.clone());
    parts::compose_switch(ui, ON, adapter.powered, move |powered| {
        actions.bluetooth(BluetoothCommand::SwitchAdapter {
            adapter: id.clone(),
            powered,
        });
    });
    if adapter.powered {
        let (actions, id) = (context.actions.clone(), adapter.id.clone());
        parts::compose_switch(
            ui,
            DISCOVERABLE,
            adapter.discoverable,
            move |discoverable| {
                actions.bluetooth(BluetoothCommand::Discoverable {
                    adapter: id.clone(),
                    discoverable,
                });
            },
        );
    }
}

fn compose_scan(ui: &mut Ui, adapter: &Adapter, context: &PageContext<'_>) {
    let scan = context.command(BluetoothCommand::Scan {
        adapter: adapter.id.clone(),
    });
    parts::compose_scan_button(ui, adapter.discovering, scan);
}

fn compose_rows(ui: &mut Ui, devices: &[&Device], context: &PageContext<'_>) {
    for device in devices {
        let connected = device.state.is_connected();
        let row = GlassRow {
            icon: icons::bluetooth_device(device.kind),
            lit: connected,
            name: &device.name,
            detail: Some(labels::device_state(device.state).to_owned()),
            level: (device.battery).map(|level| labels::battery(level, tint::SECONDARY)),
            mark: None,
            end: if connected {
                RowEnd::CheckedOpens
            } else if device.paired {
                RowEnd::Linked
            } else {
                RowEnd::Opens
            },
        };
        parts::compose_row_button(ui, &row, chooser(device, context));
    }
}

fn chooser(device: &Device, context: &PageContext<'_>) -> Box<dyn FnMut()> {
    let navigation = context.navigation.clone();
    let id = device.id.clone();
    match device.state {
        DeviceState::Connected | DeviceState::Disconnecting => {
            Box::new(move || navigation.open(Page::Details { device: id.clone() }))
        }
        DeviceState::Paired | DeviceState::Connecting if device.paired => {
            Box::new(context.command(BluetoothCommand::Connect { device: id }))
        }
        DeviceState::Paired
        | DeviceState::Connecting
        | DeviceState::Pairing
        | DeviceState::Available => {
            Box::new(move || navigation.open(Page::Pair { device: id.clone() }))
        }
    }
}
