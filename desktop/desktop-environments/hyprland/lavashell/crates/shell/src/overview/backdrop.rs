// SPDX-License-Identifier: GPL-3.0-only
use super::shown::ShownWallpaper;
use lavashell::prelude::*;

// The shade over the dimmed wallpaper is oklch(0.12 0.02 265 / 0.35) in sRGB, and the same
// colour, opaque, stands in for a wallpaper that is not ready yet.
const SHADE: Color = Color::rgba(0x03_06_0d, 0x59);
const BASE: Color = Color::rgb(0x03_06_0d);

pub fn compose(ui: &mut Ui, wallpaper: Option<&ShownWallpaper>, fade: Modifier) {
    let size = ui.viewport().size;
    let area = Modifier::new().fill_max_width().fill_max_height();
    ui.stack(area.clone().then(fade).background(BASE), |ui| {
        if let Some(wallpaper) = wallpaper {
            let backdrop = wallpaper.backdrop.clone();
            ui.image(backdrop, size, ImageFit::cover(), Modifier::new());
        }
        ui.column(area.background(SHADE), |_| {});
    });
}
