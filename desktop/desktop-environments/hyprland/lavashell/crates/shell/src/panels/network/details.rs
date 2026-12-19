// SPDX-License-Identifier: GPL-3.0-only
use super::{Page, PageContext, labels};
use crate::panels::page_parts::{self as parts, Fact, GlassRow, Pill, PillLook, RowEnd};
use crate::{format, icons};
use hyprland_glass::tint;
use hyprland_shell_data::network::{Device, Medium, NetworkCommand, WifiNetwork};
use lavashell::prelude::*;

const PROPERTIES: &str = "Properties";
const ROUTES: &str = "Routes";
const DISCONNECT: &str = "Disconnect";

pub fn compose(ui: &mut Ui, device: &Device, context: &PageContext<'_>) {
    parts::compose_page_header(ui, labels::device_name(device), None, context.back());
    let joined = match &device.medium {
        Medium::Wifi(networks) => networks.joined.as_ref(),
        Medium::Cable => None,
    };
    let (narrow, wide) = facts(device, joined);
    parts::compose_facts(ui, &narrow, &wide);
    parts::compose_section_label(ui, PROPERTIES, |_| {});
    let routes = GlassRow {
        icon: icons::routes(),
        lit: false,
        name: ROUTES,
        detail: None,
        level: None,
        mark: None,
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

fn compose_disconnect(ui: &mut Ui, device: &Device, context: &PageContext<'_>) {
    let (actions, interface) = (context.actions.clone(), device.interface.clone());
    let disconnect = move || {
        actions.network(NetworkCommand::Disconnect {
            interface: interface.clone(),
        });
    };
    let pill = Pill {
        label: DISCONNECT,
        look: PillLook::Plain(tint::ERROR),
        enabled: true,
    };
    parts::compose_pill_button(ui, &pill, disconnect);
}
