// SPDX-License-Identifier: GPL-3.0-only
use super::button::{self, BarButton, STATUS};
use crate::actions::Actions;
use crate::icons;
use crate::panels::Panel;
use crate::readings::Readings;
use hyprland_glass::tint;
use hyprland_shell_data::bluetooth::{Bluetooth, BluetoothSummary};
use hyprland_shell_data::network::Network;
use hyprland_shell_data::volume::{DefaultVolume, VolumeCommand};
use lavashell::prelude::*;

pub fn compose(ui: &mut Ui, readings: &Readings, actions: &Actions) {
    ui.row(Modifier::new().align_items(Align::Center), |ui| {
        if let Some(bluetooth) = (readings
            .bluetooth
            .with(|bluetooth| bluetooth.as_ref().map(Bluetooth::summary)))
        .filter(|summary| *summary != BluetoothSummary::NoAdapter)
        {
            let tint = match bluetooth {
                BluetoothSummary::Connected { .. } => tint::ACCENT,
                BluetoothSummary::On => tint::TEXT,
                BluetoothSummary::Off | BluetoothSummary::NoAdapter => tint::FAINT,
            };
            let opener = status(icons::bluetooth(&bluetooth), "Bluetooth", tint);
            compose_opener(ui, opener, Modifier::new(), actions, Panel::Bluetooth);
        }

        let connected = readings.network.with(|network| {
            network
                .as_ref()
                .is_some_and(|network: &Network| network.connected)
        });
        let tint = if connected { tint::TEXT } else { tint::FAINT };
        let opener = status(icons::network(connected), "Network", tint);
        compose_opener(ui, opener, Modifier::new(), actions, Panel::Network);

        let volume =
            (readings.volume).with(|volume| volume.as_ref().and_then(DefaultVolume::volume));
        let tint = if volume.is_some_and(|volume| volume.muted) {
            tint::MUTED
        } else {
            tint::BLUE
        };
        let muting = actions.clone();
        let mute = Modifier::new().on_context(move |_| muting.volume(VolumeCommand::ToggleMute));
        let opener = status(icons::volume(volume), "Volume", tint);
        compose_opener(ui, opener, mute, actions, Panel::Audio);

        let opener = status(icons::more(), "Quick settings", tint::SECONDARY);
        compose_opener(ui, opener, Modifier::new(), actions, Panel::QuickSettings);
    });
}

fn status(icon: &'static Icon, name: &'static str, tint: Color) -> BarButton {
    BarButton {
        icon,
        name,
        tint,
        size: STATUS,
    }
}

fn compose_opener(
    ui: &mut Ui,
    opener: BarButton,
    extra: Modifier,
    actions: &Actions,
    panel: Panel,
) {
    let actions = actions.clone();
    button::compose(ui, opener, extra, move || actions.toggle_panel(panel));
}
