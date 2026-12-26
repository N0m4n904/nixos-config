// SPDX-License-Identifier: GPL-3.0-only
use super::window_spread::{self, SIDE_MARGIN, WindowSpread};
use super::{Opener, screen, shown};
use crate::readings::Readings;
use lavashell::prelude::*;

pub fn compose(ui: &mut Ui, readings: &Readings, output: &State<MonitorInfo>, opener: &Opener) {
    let output = screen::output_name(output);
    let backdrop = screen::backdrop_of(readings, output.as_deref());
    let windows = readings.overview_windows.get();
    let windows = shown::windows_on(&windows, output.as_deref());
    let monitor = ui.viewport().size;
    let area = Size::new(
        monitor.width - SIDE_MARGIN * 2.0,
        monitor.height - SIDE_MARGIN * 2.0,
    );
    let window_spread = WindowSpread {
        windows: &windows,
        spread: &window_spread::spread_of(&windows, area),
        area,
        selected: None,
    };
    let (overview, screen) = (&opener.overview, Modifier::new());
    screen::compose(ui, overview, backdrop.as_ref(), screen, |ui, motion| {
        if motion.has_opened {
            window_spread.request_pictures(ui, &opener.actions);
        }
        let centred = Modifier::new()
            .fill_max_width()
            .fill_max_height()
            .align_items(Align::Center);
        ui.column(centred.then(motion.fade).then(motion.growth), |ui| {
            ui.space(Modifier::new());
            window_spread.compose(ui, opener);
            ui.space(Modifier::new());
        });
    });
}
