// SPDX-License-Identifier: GPL-3.0-only
use super::{Page, PageContext, TITLE};
use crate::icons;
use crate::panels::page_parts::{self as parts, GlassRow, RowEnd};
use hyprland_shell_data::bluetooth::Adapter;
use lavashell::prelude::*;

pub fn compose(ui: &mut Ui, adapters: &[Adapter], context: &PageContext<'_>) {
    parts::compose_title(ui, TITLE);
    let mut powered_first: Vec<&Adapter> = adapters.iter().collect();
    powered_first.sort_by_key(|adapter| !adapter.powered);
    for adapter in powered_first {
        let row = GlassRow {
            icon: icons::bluetooth_adapter(adapter.powered),
            lit: adapter.powered,
            name: &adapter.name,
            detail: Some(
                if adapter.powered {
                    "Enabled"
                } else {
                    "Disabled"
                }
                .to_owned(),
            ),
            level: None,
            mark: None,
            end: RowEnd::Opens,
        };
        let (navigation, id) = (context.navigation.clone(), adapter.id.clone());
        parts::compose_row_button(ui, &row, move || {
            navigation.open(Page::Devices {
                adapter: id.clone(),
            });
        });
    }
}
