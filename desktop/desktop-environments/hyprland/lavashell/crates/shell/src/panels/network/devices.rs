// SPDX-License-Identifier: GPL-3.0-only
use super::{Page, PageContext, labels};
use crate::icons;
use crate::panels::page_parts::{self as parts, GlassRow, RowEnd};
use hyprland_shell_data::network::{Device, Medium, NetworkCommand};
use lavashell::prelude::*;

const TITLE: &str = "Network";
const NO_DEVICES: &str = "No network devices";

pub fn compose(ui: &mut Ui, devices: &[Device], context: &PageContext<'_>) {
    parts::compose_title(ui, TITLE);
    if devices.is_empty() {
        parts::compose_note(ui, NO_DEVICES);
        return;
    }
    for device in devices {
        let row = GlassRow {
            icon: device_icon(device),
            lit: device.connected,
            name: labels::device_name(device),
            detail: Some(labels::connection_state(device.connected).to_owned()),
            level: None,
            mark: device.primary.then(icons::default_route),
            end: RowEnd::Opens,
        };
        parts::compose_row_button(ui, &row, opener(device, context));
    }
}

fn device_icon(device: &Device) -> &'static Icon {
    match device.medium {
        Medium::Cable => icons::ethernet(),
        Medium::Wifi(_) => icons::wifi(device.connected),
    }
}

fn opener(device: &Device, context: &PageContext<'_>) -> impl FnMut() + 'static {
    let (navigation, actions) = (context.navigation.clone(), context.actions.clone());
    let interface = device.interface.clone();
    let wifi = matches!(device.medium, Medium::Wifi(_));
    move || {
        let interface = interface.clone();
        if wifi {
            actions.network(NetworkCommand::Scan {
                interface: interface.clone(),
            });
            navigation.open(Page::WifiList { interface });
        } else {
            navigation.open(Page::Details { interface });
        }
    }
}
