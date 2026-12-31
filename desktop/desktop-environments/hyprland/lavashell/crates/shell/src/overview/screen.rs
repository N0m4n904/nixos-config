// SPDX-License-Identifier: GPL-3.0-only
use super::Overview;
use crate::opening::OpeningMotion;
use crate::readings::Readings;
use hyprland_wallpaper::draw_backdrop;
use lavashell::prelude::*;

const NAMESPACE: &str = "hyprland-shell-overview";
const CLOSED_SIZE: f64 = 0.96;

pub fn surface(overview: &Overview) -> LayerSurface {
    let opening = overview.opening.clone();
    LayerSurface::new(NAMESPACE)
        .placement(AxisPlacement::Fill, AxisPlacement::Fill)
        .exclusive_zone(ExclusiveZone::IgnoreOthers)
        .shown_when(move || opening.is_on_screen())
}

pub fn output_name(output: &State<MonitorInfo>) -> Option<String> {
    output.peek_with(|output| output.name.clone())
}

pub fn backdrop_of(readings: &Readings, output: Option<&str>) -> Option<Image> {
    let backdrops = readings.overview_backdrops.get();
    output.and_then(|output| backdrops.get(output).cloned())
}

pub fn compose(
    ui: &mut Ui,
    overview: &Overview,
    backdrop: Option<&Image>,
    screen: Modifier,
    content: impl FnOnce(&mut Ui, OpeningMotion),
) {
    let closing = overview.clone();
    let motion = OpeningMotion::of(ui, &overview.opening, CLOSED_SIZE);
    let screen = screen
        .fill_max_width()
        .fill_max_height()
        .on_activate(move |_| closing.close());
    ui.stack(screen, |ui| {
        draw_backdrop(ui, backdrop, motion.fade.clone());
        content(ui, motion);
    });
}
