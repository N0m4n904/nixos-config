// SPDX-License-Identifier: GPL-3.0-only
mod search_field;

use hyprland_glass as glass;
use lavashell::prelude::*;

const NAMESPACE: &str = "hyprland-shell-overview";
const TOP_GAP: Dp = Dp::new(20.0);
const SECTION_GAP: Dp = Dp::new(36.0);

pub struct OverviewToggled;

#[derive(Clone)]
pub struct Overview {
    shown: State<bool>,
    grab: FocusGrab,
}

impl Overview {
    pub fn new() -> Self {
        let shown = State::new(false);
        let (grabbed, cleared) = (shown.clone(), shown.clone());
        let grab = FocusGrab::new(
            move || grabbed.peek(),
            move || cleared.set_if_changed(false),
        );
        Self { shown, grab }
    }

    pub fn toggle(&self) {
        self.shown.update(|shown| *shown = !*shown);
    }

    pub fn close(&self) {
        self.shown.set_if_changed(false);
    }

    pub fn is_shown(&self) -> bool {
        self.shown.get()
    }

    pub fn focus_grab(&self) -> FocusGrab {
        self.grab.clone()
    }
}

pub fn layer(overview: &Overview) -> Layer {
    let shown = overview.clone();
    let surface = LayerSurface::new(NAMESPACE)
        .placement(AxisPlacement::Fill, AxisPlacement::Fill)
        .exclusive_zone(ExclusiveZone::Reserve(NonNegativeDp::ZERO))
        .background_blur(BackgroundBlur::Backdrops)
        .keyboard(true)
        .focus_grab(overview.focus_grab())
        .shown_when(move || shown.is_shown());
    let overview = overview.clone();
    Layer::new(surface, move |ui| compose(ui, &overview))
}

fn compose(ui: &mut Ui, overview: &Overview) {
    let closing = overview.clone();
    ui.on_shortcut(Shortcut::key(Key::Escape), move || closing.close());
    let closing = overview.clone();
    let backdrop = Modifier::new()
        .fill_max_width()
        .fill_max_height()
        .material(glass::scrim(), Corners::all(Dp::ZERO))
        .padding_xy(Dp::ZERO, TOP_GAP)
        .gap(SECTION_GAP)
        .align_items(Align::Center)
        .on_activate(move |_| closing.close());
    ui.column(backdrop, |ui| {
        let query = ui.state("query", String::new);
        search_field::compose(ui, &query);
        ui.column(
            Modifier::new().weight(1.0),
            |_| { /* window row and app grid */ },
        );
    });
}
