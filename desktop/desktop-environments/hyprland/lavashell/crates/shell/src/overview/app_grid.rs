// SPDX-License-Identifier: GPL-3.0-only
use super::Opener;
use super::item_look::item_look;
use super::shown::ShownApp;
use crate::window_commands::WindowCommand;
use hyprland_glass::{tint, type_size};
use lavashell::prelude::*;
use std::iter;
use std::num::NonZeroUsize;

pub const CELL: Size = Size::new(Dp::new(144.0), Dp::new(136.0));
const INSET: Dp = Dp::new(6.0);
const TILE: Size = Size::new(
    Dp::new(CELL.width.get() - 2.0 * INSET.get()),
    Dp::new(CELL.height.get() - 2.0 * INSET.get()),
);
const ROUNDING: Dp = Dp::new(22.0);
const TOP_PADDING: Dp = Dp::new(12.0);
const SIDE_PADDING: Dp = Dp::new(8.0);
const ICON: Dp = Dp::new(64.0);
const LABEL_GAP: Dp = Dp::new(8.0);
const LABEL_LINES: usize = 2;

pub struct AppGrid<'a> {
    pub apps: &'a [&'a ShownApp],
    pub columns: NonZeroUsize,
    pub selected: Option<usize>,
    pub scroll: &'a ScrollState,
}

pub fn row_span(index: usize, columns: NonZeroUsize) -> Option<(Dp, Dp)> {
    let top = CELL.height * f64::from(u32::try_from(index / columns).ok()?);
    Some((top, top + CELL.height))
}

pub fn width(count: usize, columns: NonZeroUsize) -> Dp {
    iter::repeat_n(CELL.width, count.min(columns.get())).sum()
}

pub fn compose(ui: &mut Ui, grid: &AppGrid<'_>, frame: Modifier, opener: &Opener) {
    let frame = frame.width(width(grid.apps.len(), grid.columns));
    ui.scroll(grid.scroll.clone(), frame, |ui| {
        for (row, apps) in grid.apps.chunks(grid.columns.get()).enumerate() {
            ui.row(Modifier::new(), |ui| {
                for (column, shown) in apps.iter().enumerate() {
                    let index = row * grid.columns.get() + column;
                    ui.key(&shown.app.id, Modifier::new().padding(INSET), |ui| {
                        compose_tile(ui, shown, grid.selected == Some(index), opener);
                    });
                }
            });
        }
    });
}

fn compose_tile(ui: &mut Ui, shown: &ShownApp, selected: bool, opener: &Opener) {
    let (opening, command) = (opener.clone(), WindowCommand::Launch(shown.app.id.clone()));
    let tile = item_look(TILE.height, ROUNDING, selected)
        .size(TILE.width, TILE.height)
        .insets(Insets {
            top: TOP_PADDING,
            left: SIDE_PADDING,
            right: SIDE_PADDING,
            ..Insets::default()
        })
        .gap(LABEL_GAP)
        .align_items(Align::Center)
        .accessible_name(shown.app.name.clone())
        .on_activate(move |_| opening.open(command.clone()));
    ui.column(tile, |ui| {
        match &shown.icon {
            Some(icon) => ui.image(
                icon.clone(),
                Size::new(ICON, ICON),
                ImageFit::Contain(ImagePlacement::default()),
                Modifier::new(),
            ),
            None => ui.spacer(ICON, ICON, Modifier::new()),
        }
        let centered = TextStyle {
            alignment: TextAlignment::Center,
            ..ui.local(&TEXT_STYLE)
        };
        let label = Modifier::new()
            .text_style(centered)
            .fill_max_width()
            .max_lines(LABEL_LINES)
            .font_size(type_size::BODY)
            .font_weight(FontWeight::MEDIUM)
            .color(tint::TEXT);
        ui.text(shown.app.name.clone(), label);
    });
}
