// SPDX-License-Identifier: GPL-3.0-only
use super::{PageContext, labels};
use crate::icons;
use crate::panels::page_parts::{self as parts, GlassRow, RowEnd};
use hyprland_shell_data::network::Device;
use lavashell::prelude::*;

const ROUTES: &str = "Routes";
const NO_ROUTES: &str = "No routes";

pub fn compose(ui: &mut Ui, device: &Device, context: &PageContext<'_>) {
    let title = labels::device_name(device);
    parts::compose_page_header(ui, title, Some(ROUTES), context.back());
    let routes = &device.addresses.routes;
    if routes.is_empty() {
        parts::compose_note(ui, NO_ROUTES);
        return;
    }
    for route in routes {
        let destination = labels::route_destination(route);
        let row = GlassRow {
            icon: icons::routes(),
            lit: route.destination.is_default(),
            name: &destination,
            detail: labels::route_summary(route),
            level: None,
            mark: None,
            end: RowEnd::Nothing,
        };
        parts::compose_row(ui, &row);
    }
}
