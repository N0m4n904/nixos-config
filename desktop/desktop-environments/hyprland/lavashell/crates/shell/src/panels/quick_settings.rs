// SPDX-License-Identifier: GPL-3.0-only
mod power;
mod tile;
mod volume;

use super::Panel;
use crate::actions::Actions;
use crate::icons;
use crate::readings::Readings;
use hyprland_shell_data::bluetooth::{Bluetooth, BluetoothCommand, BluetoothSummary};
use hyprland_shell_data::network::{Ethernet, Network, NetworkCommand, Wifi};
use lavashell::prelude::*;
use tile::{IconPress, Tile};

const TILE_GAP: Dp = Dp::new(10.0);
const UNAVAILABLE: &str = "Unavailable";
const ON: &str = "On";
const OFF: &str = "Off";
const DISCONNECTED: &str = "Disconnected";

pub fn compose(ui: &mut Ui, readings: &Readings, actions: &Actions) {
    let network = readings.network.get();
    ui.row(Modifier::new().fill_max_width().gap(TILE_GAP), |ui| {
        let wifi = network.as_ref().and_then(|network| network.wifi.as_ref());
        compose_wifi(ui, wifi, actions);
        compose_bluetooth(ui, readings.bluetooth.get().as_ref(), actions);
    });
    if let Some(ethernet) = network.and_then(|network: Network| network.ethernet) {
        compose_ethernet(ui, ethernet, actions);
    }
    volume::compose(ui, &readings.volume, actions);
    power::compose(ui, actions);
}

fn compose_wifi(ui: &mut Ui, wifi: Option<&Wifi>, actions: &Actions) {
    let enabled = wifi.is_some_and(|wifi| wifi.enabled);
    let subtitle = match wifi {
        None => UNAVAILABLE.to_owned(),
        Some(Wifi {
            connection: Some(connection),
            ..
        }) => connection.clone(),
        Some(Wifi { enabled: true, .. }) => ON.to_owned(),
        Some(Wifi { enabled: false, .. }) => OFF.to_owned(),
    };
    let tile = Tile {
        icon: icons::wifi(enabled),
        label: "Wi-Fi",
        subtitle,
        lit: enabled,
        available: wifi.is_some(),
    };
    let switching = actions.clone();
    let switch = IconPress::Switches(Box::new(move || {
        switching.network(NetworkCommand::SwitchWifi { enabled: !enabled });
    }));
    tile::compose(
        ui,
        &tile,
        half_width(),
        switch,
        opener(actions, Panel::Network),
    );
}

fn compose_bluetooth(ui: &mut Ui, bluetooth: Option<&Bluetooth>, actions: &Actions) {
    let summary = bluetooth.map_or(BluetoothSummary::NoAdapter, Bluetooth::summary);
    let powered = matches!(
        summary,
        BluetoothSummary::On | BluetoothSummary::Connected { .. }
    );
    let subtitle = match &summary {
        BluetoothSummary::NoAdapter => UNAVAILABLE.to_owned(),
        BluetoothSummary::Off => OFF.to_owned(),
        BluetoothSummary::On => ON.to_owned(),
        BluetoothSummary::Connected { device } => device.clone(),
    };
    let tile = Tile {
        icon: icons::bluetooth(&summary),
        label: "Bluetooth",
        subtitle,
        lit: powered,
        available: summary != BluetoothSummary::NoAdapter,
    };
    let default_adapter = bluetooth
        .and_then(Bluetooth::default_adapter)
        .map(|adapter| adapter.id.clone());
    let switch = default_adapter.map_or(IconPress::Nothing, |adapter| {
        let switching = actions.clone();
        IconPress::Switches(Box::new(move || {
            switching.bluetooth(BluetoothCommand::SwitchAdapter {
                adapter: adapter.clone(),
                powered: !powered,
            });
        }))
    });
    tile::compose(
        ui,
        &tile,
        half_width(),
        switch,
        opener(actions, Panel::Bluetooth),
    );
}

fn compose_ethernet(ui: &mut Ui, ethernet: Ethernet, actions: &Actions) {
    let tile = Tile {
        icon: icons::ethernet(),
        label: "Ethernet",
        lit: ethernet.connection.is_some(),
        subtitle: ethernet
            .connection
            .unwrap_or_else(|| DISCONNECTED.to_owned()),
        available: true,
    };
    let full_width = Modifier::new().fill_max_width();
    let opens = opener(actions, Panel::Network);
    tile::compose(ui, &tile, full_width, IconPress::Nothing, opens);
}

fn half_width() -> Modifier {
    Modifier::new().weight(1.0)
}

fn opener(actions: &Actions, panel: Panel) -> impl FnMut() + 'static {
    let actions = actions.clone();
    move || actions.toggle_panel(panel)
}
