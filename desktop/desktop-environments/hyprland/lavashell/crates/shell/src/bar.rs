// SPDX-License-Identifier: GPL-3.0-only
mod battery;
pub mod button;
mod clock;
mod media;
mod metric;
mod status;
mod tray;
mod vitals;

use crate::actions::Actions;
use crate::icons;
use crate::readings::Readings;
use crate::settings::MonitorDescription;
use crate::tray_menu::{self, MenuPlacement};
use button::BarButton;
use hyprland_glass::{self as glass, tint};
use lavashell::SetupError;
use lavashell::prelude::*;

const NAMESPACE: &str = "hyprland-shell-bar";
pub const BAR_HEIGHT: Dp = Dp::new(32.0);
pub const BAR_MARGIN: Dp = Dp::new(4.0);
const PADDING: Dp = Dp::new(8.0);
const GAP: Dp = Dp::new(4.0);
const SECTION_GAP: Dp = Dp::new(8.0);

pub fn add(
    app: &mut App,
    monitor: MonitorDescription,
    readings: Readings,
    actions: Actions,
) -> Result<(), SetupError> {
    app.layers_per_output(move |output| {
        let shown_here = output.peek_with(|output| {
            (output.description.as_deref()).is_some_and(|description| monitor.matches(description))
        });
        if !shown_here {
            return Vec::new();
        }
        let placement = MenuPlacement::new(output);
        vec![
            bar_layer(&readings, &actions, &placement),
            tray_menu::layer(&readings, &actions, &placement),
        ]
    })
}

fn bar_layer(readings: &Readings, actions: &Actions, placement: &MenuPlacement) -> Layer {
    let surface = LayerSurface::new(NAMESPACE).background_blur(BackgroundBlur::Backdrops);
    let (readings, actions, placement) = (readings.clone(), actions.clone(), placement.clone());
    Layer::new(surface, move |ui| {
        compose(ui, &readings, &actions, &placement);
    })
}

fn compose(ui: &mut Ui, readings: &Readings, actions: &Actions, placement: &MenuPlacement) {
    let pill = Modifier::new()
        .fill_max_width()
        .height(BAR_HEIGHT)
        .material(
            glass::bar(WindowActivation::Active, BAR_HEIGHT),
            Corners::all(BAR_HEIGHT / 2.0),
        )
        .align_items(Align::Center)
        .padding_xy(PADDING, Dp::ZERO);
    let edges = Modifier::new().fill_max_width().padding(BAR_MARGIN);
    ui.column(edges, |ui| {
        ui.row(pill, |ui| {
            let left = Modifier::new().weight(1.0).align_items(Align::Center);
            ui.row(left, |ui| vitals::compose(ui, &readings.vitals));
            clock::compose(ui, &readings.now);
            let right = Modifier::new()
                .weight(1.0)
                .gap(GAP)
                .align_items(Align::Center);
            ui.row(right, |ui| {
                ui.space(Modifier::new().weight(1.0));
                media::compose(ui, &readings.media, actions);
                tray::compose(ui, &readings.tray, actions, placement);
                compose_clipboard(ui, actions);
                battery::compose(ui, &readings.battery);
                status::compose(ui, readings, actions);
            });
        });
    });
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
        actions.open_clipboard_history();
    });
}
