// SPDX-License-Identifier: GPL-3.0-only
use super::{Page, PageContext, join, labels};
use crate::icons;
use crate::panels::page_parts::{self as parts, GlassRow, RowEnd};
use hyprland_shell_data::network::{
    Device, JoinFailure, JoinOutcome, JoinRequest, NetworkCommand, WifiNetwork, WifiNetworks,
};
use lavashell::prelude::*;

const AVAILABLE: &str = "Available networks";
const SCANNING: &str = "Scanning…";
const NO_NETWORKS: &str = "No networks found";
const CONNECTING: &str = "Connecting…";
// The quickshell panel listed at most ten networks; the draft keeps that.
const SHOWN_NETWORKS: usize = 10;

pub fn compose(ui: &mut Ui, device: &Device, networks: &WifiNetworks, context: &PageContext<'_>) {
    parts::compose_page_header(ui, labels::device_name(device), None, context.back());
    parts::compose_section_label(ui, AVAILABLE, |ui| {
        compose_scan(ui, device, networks.scanning, context);
    });
    let asked = ui.state("asked-to-join", || None::<String>);
    let asked_network =
        (asked.get()).and_then(|name| networks.nearby.iter().find(|network| network.name == name));
    if let Some(network) = asked_network {
        match context.outcome_for(&device.interface, &network.name) {
            Some(JoinOutcome::Failed(JoinFailure::PasswordRejected))
                if network.security.needs_passphrase() =>
            {
                asked.set(None);
                let focus = ui.focus_requests();
                join::open(context.navigation, &focus, &device.interface, network, true);
            }
            Some(JoinOutcome::Failed(failure)) => {
                parts::compose_error(ui, labels::join_failure(failure));
            }
            Some(JoinOutcome::Pending | JoinOutcome::Joined) | None => {}
        }
    }
    if networks.nearby.is_empty() {
        parts::compose_note(
            ui,
            if networks.scanning {
                SCANNING
            } else {
                NO_NETWORKS
            },
        );
        return;
    }
    for network in networks.nearby.iter().take(SHOWN_NETWORKS) {
        let joined = (networks.joined.as_ref()).is_some_and(|joined| joined.name == network.name);
        let pending =
            context.outcome_for(&device.interface, &network.name) == Some(JoinOutcome::Pending);
        let row = GlassRow {
            icon: icons::wifi_signal(network.signal),
            lit: joined,
            name: &network.name,
            detail: Some(if pending {
                CONNECTING.to_owned()
            } else {
                labels::network_summary(network)
            }),
            level: None,
            mark: None,
            end: if joined {
                RowEnd::Checked
            } else {
                RowEnd::Opens
            },
        };
        let press = chooser(ui, device, network, joined, &asked, context);
        parts::compose_row_button(ui, &row, press);
    }
}

fn chooser(
    ui: &Ui,
    device: &Device,
    network: &WifiNetwork,
    joined: bool,
    asked: &State<Option<String>>,
    context: &PageContext<'_>,
) -> Box<dyn FnMut()> {
    let (navigation, actions) = (context.navigation.clone(), context.actions.clone());
    let interface = device.interface.clone();
    if joined {
        return Box::new(move || {
            navigation.open(Page::Details {
                interface: interface.clone(),
            });
        });
    }
    if network.security.needs_passphrase() && !network.saved {
        let (focus, wanted) = (ui.focus_requests(), network.clone());
        return Box::new(move || join::open(&navigation, &focus, &interface, &wanted, false));
    }
    let (asking, name) = (asked.clone(), network.name.clone());
    Box::new(move || {
        asking.set(Some(name.clone()));
        actions.network(NetworkCommand::Join(JoinRequest {
            interface: interface.clone(),
            network: name.clone(),
            passphrase: None,
        }));
    })
}

fn compose_scan(ui: &mut Ui, device: &Device, scanning: bool, context: &PageContext<'_>) {
    let (actions, interface) = (context.actions.clone(), device.interface.clone());
    parts::compose_scan_button(ui, scanning, move || {
        actions.network(NetworkCommand::Scan {
            interface: interface.clone(),
        });
    });
}
