// SPDX-License-Identifier: GPL-3.0-only
mod card;

use crate::actions::Actions;
use crate::readings::Readings;
use lavashell::prelude::*;

const NAMESPACE: &str = "hyprland-shell-notifications";
const GAP: Dp = Dp::new(8.0);
const SCREEN_GAP: FiniteDp = constant!(FiniteDp::try_new(GAP));

pub fn layer(readings: &Readings, actions: &Actions, output: &State<MonitorInfo>) -> Layer {
    let (open, focused, output) = (
        readings.notifications.clone(),
        readings.focused_monitor.clone(),
        output.clone(),
    );
    let surface = LayerSurface::new(NAMESPACE)
        .layout_state(State::new(under_the_clock()))
        .background_blur(BackgroundBlur::Backdrops)
        .shown_when(move || {
            let has_focus = focused.with(|focused| {
                output.with(|output| {
                    (focused.as_ref()).is_some_and(|name| output.name.as_ref() == Some(name))
                })
            });
            has_focus && open.with(|open| !open.is_empty())
        });
    let (open, actions) = (readings.notifications.clone(), actions.clone());
    Layer::new(surface, move |ui| {
        ui.column(Modifier::new().gap(GAP), |ui| {
            for shown in open.get() {
                ui.key(shown.notification.id, Modifier::new(), |ui| {
                    card::compose(ui, &shown, &actions);
                });
            }
        });
    })
}

fn under_the_clock() -> LayerLayout {
    LayerLayout {
        margins: LayerMargins {
            top: SCREEN_GAP,
            ..LayerMargins::default()
        },
        horizontal: AxisPlacement::Center(Extent::Content),
        vertical: AxisPlacement::Start(Extent::Content),
        exclusive_zone: ExclusiveZone::Reserve(NonNegativeDp::ZERO),
    }
}
