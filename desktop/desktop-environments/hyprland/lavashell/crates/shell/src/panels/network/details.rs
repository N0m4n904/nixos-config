// SPDX-License-Identifier: GPL-3.0-only
use super::parts::{self, GlassRow, RowEnd, caption};
use super::{Page, PageContext, labels};
use crate::{format, icons};
use hyprland_glass::{self as glass, tint, type_size};
use hyprland_shell_data::network::{Device, Medium, NetworkCommand, WifiNetwork};
use lavashell::prelude::*;

const PROPERTIES: &str = "Properties";
const ROUTES: &str = "Routes";
const DISCONNECT: &str = "Disconnect";
const FACT_GAP: Dp = Dp::new(6.0);
const COLUMN_GAP: Dp = Dp::new(10.0);
const INSET: Dp = Dp::new(4.0);
const VALUE_SIZE: Sp = Sp::new(12.0);
const BUTTON_HEIGHT: Dp = Dp::new(36.0);

struct Fact {
    label: &'static str,
    value: String,
    ink: Color,
}

pub fn compose(ui: &mut Ui, device: &Device, context: &PageContext<'_>) {
    parts::compose_page_header(ui, labels::device_name(device), None, context.back());
    let joined = match &device.medium {
        Medium::Wifi(networks) => networks.joined.as_ref(),
        Medium::Cable => None,
    };
    let (narrow, wide) = facts(device, joined);
    compose_facts(ui, &narrow, &wide);
    parts::compose_section_label(ui, PROPERTIES, |_| {});
    let routes = GlassRow {
        icon: icons::routes(),
        lit: false,
        name: ROUTES,
        detail: None,
        default_route: false,
        end: RowEnd::Opens,
    };
    let (navigation, interface) = (context.navigation.clone(), device.interface.clone());
    parts::compose_row_button(ui, &routes, move || {
        navigation.open(Page::Routes {
            interface: interface.clone(),
        });
    });
    if joined.is_some() && device.connected {
        compose_disconnect(ui, device, context);
    }
}

fn facts(device: &Device, joined: Option<&WifiNetwork>) -> (Vec<Fact>, Vec<Fact>) {
    let fact = |label, value: Option<String>| {
        value.map(|value| Fact {
            label,
            value,
            ink: tint::TEXT,
        })
    };
    let status = Fact {
        label: "Status",
        value: labels::connection_state(device.connected).to_owned(),
        ink: if device.connected {
            tint::GOOD
        } else {
            tint::MUTED
        },
    };
    let addresses = &device.addresses;
    let narrow = [
        Some(status),
        fact("Interface", Some(device.interface.clone())),
        fact("Network", joined.map(|network| network.name.clone())),
        fact(
            "Signal",
            (joined.and_then(|network| network.signal)).map(labels::signal),
        ),
        fact(
            "Band",
            (joined.and_then(|network| network.band)).map(|band| labels::band(band).to_owned()),
        ),
        fact(
            "Channel",
            (joined.and_then(|network| network.channel)).map(|channel| channel.to_string()),
        ),
        fact("Speed", device.speed.map(format::link_speed)),
        fact(
            "Gateway",
            addresses.gateway.map(|gateway| gateway.to_string()),
        ),
        fact("IPv4", addresses.ipv4.map(|address| address.to_string())),
        fact("MAC", device.mac.clone()),
        fact("BSSID", joined.map(|network| network.bssid.clone())),
    ];
    let wide = [fact(
        "IPv6",
        addresses.ipv6.map(|address| address.to_string()),
    )];
    (
        narrow.into_iter().flatten().collect(),
        wide.into_iter().flatten().collect(),
    )
}

fn compose_facts(ui: &mut Ui, narrow: &[Fact], wide: &[Fact]) {
    let grid = Modifier::new()
        .fill_max_width()
        .padding_xy(INSET, Dp::new(2.0))
        .gap(FACT_GAP);
    ui.column(grid, |ui| {
        for pair in narrow.chunks(2) {
            ui.row(Modifier::new().fill_max_width().gap(COLUMN_GAP), |ui| {
                for fact in pair {
                    compose_fact(ui, fact);
                }
                if pair.len() == 1 {
                    ui.space(Modifier::new().weight(1.0));
                }
            });
        }
        for fact in wide {
            ui.row(Modifier::new().fill_max_width(), |ui| {
                compose_fact(ui, fact);
            });
        }
    });
}

fn compose_fact(ui: &mut Ui, fact: &Fact) {
    ui.column(Modifier::new().weight(1.0), |ui| {
        ui.text(fact.label, caption(tint::SECONDARY).max_lines(1));
        let value = Modifier::new()
            .max_lines(1)
            .font_size(VALUE_SIZE)
            .color(fact.ink);
        ui.text(fact.value.clone(), value);
    });
}

fn compose_disconnect(ui: &mut Ui, device: &Device, context: &PageContext<'_>) {
    let (actions, interface) = (context.actions.clone(), device.interface.clone());
    let disconnect = move || {
        actions.network(NetworkCommand::Disconnect {
            interface: interface.clone(),
        });
    };
    let button = Modifier::new()
        .fill_max_width()
        .height(BUTTON_HEIGHT)
        .material(
            glass::button(BUTTON_HEIGHT),
            Corners::all(BUTTON_HEIGHT / 2.0),
        )
        .accessible_name(DISCONNECT);
    ui.button(button, disconnect, |ui| {
        let line = Modifier::new()
            .fill_max_width()
            .fill_max_height()
            .align_items(Align::Center);
        ui.row(line, |ui| {
            ui.space(Modifier::new());
            let text = Modifier::new()
                .font_size(type_size::BODY)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(tint::ERROR);
            ui.text(DISCONNECT, text);
            ui.space(Modifier::new());
        });
    });
}
