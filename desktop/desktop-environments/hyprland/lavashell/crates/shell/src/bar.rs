// SPDX-License-Identifier: GPL-3.0-only
mod battery;
pub mod button;
mod clock;
mod media;
mod metric;
mod pour;
mod status;
mod tray;
mod vitals;

use crate::actions::Actions;
use crate::icons;
use crate::panels::Panel;
use crate::readings::Readings;
use crate::tray_menu::{self, MenuPlacement};
use button::BarButton;
use hyprland_glass::tint;
use lavashell::prelude::*;
use pour::Pour;

const NAMESPACE: &str = "hyprland-shell-bar";
pub const BAR_HEIGHT: Dp = Dp::new(32.0);
pub const BAR_MARGIN: Dp = Dp::new(4.0);
pub const ROOM: Dp = Dp::new(BAR_HEIGHT.get() + 2.0 * BAR_MARGIN.get());
const PADDING: Dp = Dp::new(8.0);
const GAP: Dp = Dp::new(4.0);
const SECTION_GAP: Dp = Dp::new(8.0);

pub fn layers(
    readings: &Readings,
    actions: &Actions,
    output: State<MonitorInfo>,
    panel_grab: &FocusGrab,
) -> Vec<Layer> {
    let placement = MenuPlacement::new(output);
    vec![
        bar_layer(readings, actions, &placement, panel_grab),
        tray_menu::layer(readings, actions, &placement),
    ]
}

fn bar_layer(
    readings: &Readings,
    actions: &Actions,
    placement: &MenuPlacement,
    panel_grab: &FocusGrab,
) -> Layer {
    let right_part_width = State::new(Dp::ZERO);
    let surface = LayerSurface::new(NAMESPACE)
        .background_blur(BackgroundBlur::Backdrops)
        .shape(reach(&readings.window_maximized, &right_part_width))
        .admitted_to_focus_grab(panel_grab.clone());
    let (readings, actions, placement) = (readings.clone(), actions.clone(), placement.clone());
    Layer::new(surface, move |ui| {
        let edges = Modifier::new().fill_max_width().padding(BAR_MARGIN);
        ui.column(edges, |ui| {
            compose(ui, &readings, &actions, &placement, &right_part_width);
        });
    })
}

/// Closed, the bar leaves the clicks beside its right part to what lies behind it.
fn reach(open: &State<bool>, right_part_width: &State<Dp>) -> WindowShape {
    let (open, right_part_width) = (open.clone(), right_part_width.clone());
    let shape = WindowShape::rounded_rect(move |size| {
        let width = if open.get() {
            size.width
        } else {
            (right_part_width.get() + BAR_MARGIN).min(size.width)
        };
        let left = size.width - width;
        Some((Rect::new(left, Dp::ZERO, width, size.height), Dp::ZERO))
    });
    shape.input_only()
}

fn compose(
    ui: &mut Ui,
    readings: &Readings,
    actions: &Actions,
    placement: &MenuPlacement,
    right_part_width: &State<Dp>,
) {
    let bar_width = ui.viewport().size.width - BAR_MARGIN * 2.0;
    let right_part = NodeRef::new();
    let pour = Pour::animate(ui, readings.window_maximized.get());
    let whole = Modifier::new().fill_max_width().height(BAR_HEIGHT);
    ui.stack(whole, |ui| {
        pour.compose_glass(ui, bar_width, &right_part);
        let parts = Modifier::new()
            .fill_max_width()
            .height(BAR_HEIGHT)
            .align_items(Align::Center);
        ui.row(parts, |ui| {
            let left = Modifier::new()
                .weight(1.0)
                .padding_xy(PADDING, Dp::ZERO)
                .align_items(Align::Center);
            ui.row(left, |ui| {
                ui.row(pour.contents_look(), |ui| {
                    vitals::compose(ui, &readings.vitals);
                });
            });
            ui.row(pour.contents_look(), |ui| clock::compose(ui, &readings.now));
            ui.row(Modifier::new().weight(1.0), |ui| {
                ui.space(Modifier::new().weight(1.0));
                let measured = right_part_width.clone();
                let right = Modifier::new()
                    .height(BAR_HEIGHT)
                    .padding_xy(PADDING, Dp::ZERO)
                    .gap(GAP)
                    .align_items(Align::Center)
                    .node_ref(&right_part)
                    .on_measure(move |size| measured.set_if_changed(size.width));
                ui.row(right, |ui| {
                    compose_right_part(ui, readings, actions, placement);
                });
            });
        });
    });
}

fn compose_right_part(
    ui: &mut Ui,
    readings: &Readings,
    actions: &Actions,
    placement: &MenuPlacement,
) {
    media::compose(ui, &readings.media, actions);
    tray::compose(ui, &readings.tray, actions, placement);
    compose_clipboard(ui, actions);
    battery::compose(ui, &readings.battery);
    status::compose(ui, readings, actions);
}

fn compose_clipboard(ui: &mut Ui, actions: &Actions) {
    let opener = BarButton {
        icon: icons::clipboard(),
        name: "Clipboard history",
        tint: tint::TEXT,
        size: button::STATUS,
    };
    let actions = actions.clone();
    button::compose(ui, opener, Modifier::new(), move || {
        actions.toggle_panel(Panel::Clipboard);
    });
}
