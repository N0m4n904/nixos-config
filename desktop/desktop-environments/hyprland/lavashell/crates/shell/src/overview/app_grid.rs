// SPDX-License-Identifier: GPL-3.0-only
use super::Opener;
use super::shown::ShownApp;
use crate::window_commands::WindowCommand;
pub use hyprland_app_tile::CELL;
use hyprland_app_tile::{self as app_tile, AppTile, Ground, INSET};
use lavashell::prelude::*;
use std::iter;
use std::num::NonZeroUsize;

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
    let tile = AppTile {
        name: &shown.app.name,
        icon: shown.icon.as_ref(),
        selected,
        ground: Ground::Dark,
    };
    app_tile::compose(ui, &tile, move |_| opening.open(command.clone()));
}
