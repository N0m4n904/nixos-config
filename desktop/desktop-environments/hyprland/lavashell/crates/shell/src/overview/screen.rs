// SPDX-License-Identifier: GPL-3.0-only
use super::Overview;
use super::shown::ShownWallpaper;
use crate::readings::Readings;
use hyprland_wallpaper::draw_backdrop;
use lavashell::prelude::*;
use std::time::Duration;

const NAMESPACE: &str = "hyprland-shell-overview";
const OPENING: Duration = Duration::from_millis(200);
const CLOSED_SIZE: f64 = 0.96;

pub fn surface(overview: &Overview) -> LayerSurface {
    let shown = overview.clone();
    LayerSurface::new(NAMESPACE)
        .placement(AxisPlacement::Fill, AxisPlacement::Fill)
        .exclusive_zone(ExclusiveZone::IgnoreOthers)
        .shown_when(move || shown.is_on_screen())
}

pub fn output_name(output: &State<MonitorInfo>) -> Option<String> {
    output.peek_with(|output| output.name.clone())
}

pub fn wallpaper_of(readings: &Readings, output: Option<&str>) -> Option<ShownWallpaper> {
    let wallpapers = readings.overview_wallpapers.get();
    output.and_then(|output| wallpapers.get(output).cloned())
}

pub fn compose(
    ui: &mut Ui,
    overview: &Overview,
    wallpaper: Option<&ShownWallpaper>,
    screen: Modifier,
    content: impl FnOnce(&mut Ui, OpeningMotion),
) {
    let closing = overview.clone();
    let motion = OpeningMotion::of(ui, overview);
    let screen = screen
        .fill_max_width()
        .fill_max_height()
        .on_activate(move |_| closing.close());
    ui.stack(screen, |ui| {
        let backdrop = wallpaper.map(|wallpaper| &wallpaper.backdrop);
        draw_backdrop(ui, backdrop, motion.fade.clone());
        content(ui, motion);
    });
}

pub struct OpeningMotion {
    pub fade: Modifier,
    pub growth: Modifier,
}

impl OpeningMotion {
    fn of(ui: &mut Ui, overview: &Overview) -> Self {
        let open = overview.is_open();
        let shown = |closed| if open { 1.0 } else { closed };
        let spec = Tween::new(OPENING).easing(Easing::QuartOut);
        let fade = ui.animate_presence("fade", shown(0.0), 0.0, spec);
        let growth = ui.animate_presence("growth", shown(CLOSED_SIZE), CLOSED_SIZE, spec);
        match fade.and_then(|fade| Ok((fade, growth?))) {
            Ok((fade, growth)) => {
                if fade.is_finished() {
                    overview.finish_closing();
                }
                Self {
                    fade: Modifier::new().animated_opacity(fade),
                    growth: Modifier::new().animated_shrink(growth),
                }
            }
            Err(failure) => {
                log::warn!("the overview cannot fade: {failure}");
                overview.finish_closing();
                Self {
                    fade: Modifier::new(),
                    growth: Modifier::new(),
                }
            }
        }
    }
}
