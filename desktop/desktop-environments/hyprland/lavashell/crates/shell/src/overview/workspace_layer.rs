// SPDX-License-Identifier: GPL-3.0-only
use super::workspace_preview::{self, WorkspacePreview};
use super::{Opener, screen};
use crate::readings::Readings;
use lavashell::prelude::*;

pub fn compose(ui: &mut Ui, readings: &Readings, output: &State<MonitorInfo>, opener: &Opener) {
    let output = screen::output_name(output);
    let wallpaper = screen::wallpaper_of(readings, output.as_deref());
    let windows = readings.overview_windows.get();
    let preview = WorkspacePreview {
        stacked: &windows,
        selected: None,
        output: output.as_deref(),
        monitor: ui.viewport().size,
        wallpaper: wallpaper.as_ref().map(|shown| &shown.workspace_preview),
    };
    let overview = &opener.overview;
    screen::compose(
        ui,
        overview,
        wallpaper.as_ref(),
        Modifier::new(),
        |ui, motion| {
            let centred = Modifier::new()
                .fill_max_width()
                .fill_max_height()
                .align_items(Align::Center);
            ui.column(centred.then(motion.fade).then(motion.growth), |ui| {
                ui.space(Modifier::new());
                workspace_preview::compose(ui, &preview, opener);
                ui.space(Modifier::new());
            });
        },
    );
}
