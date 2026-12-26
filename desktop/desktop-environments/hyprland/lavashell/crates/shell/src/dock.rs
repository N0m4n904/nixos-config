// SPDX-License-Identifier: GPL-3.0-only
mod arrangement;
pub mod shown;
mod tile;

use crate::actions::Actions;
use crate::bar::{BAR_MARGIN, button};
use crate::icons;
use crate::overview::Overview;
use crate::readings::Readings;
use button::{BarButton, ButtonSize};
use hyprland_glass::{self as glass, tint};
use lavashell::prelude::*;
use shown::ShownDock;

const NAMESPACE: &str = "hyprland-shell-dock";
const PADDING: Dp = Dp::new(6.0);
const SIDE_PADDING: Dp = Dp::new(14.0);
const HEIGHT: Dp = Dp::new(tile::SIDE.get() + 2.0 * PADDING.get());
const EDGE_GAP: Dp = Dp::new(2.0 * BAR_MARGIN.get());
pub const ROOM: Dp = Dp::new(HEIGHT.get() + EDGE_GAP.get());
// Hidden, the dock leaves everything above this strip to the window behind it.
const REVEALING_EDGE: Dp = Dp::new(2.0);
const SEPARATOR_WIDTH: Dp = Dp::new(1.0);
const SEPARATOR_HEIGHT: Dp = Dp::new(0.6 * tile::ICON.get());
const LAUNCHER: ButtonSize = ButtonSize {
    diameter: tile::ICON,
    icon: Dp::new(28.0),
};

pub fn layer(readings: &Readings, actions: &Actions, overview: &Overview) -> Layer {
    let pointer = State::new(InteractionState::default());
    let surface = LayerSurface::new(NAMESPACE)
        .level(LayerLevel::Overlay)
        .placement(
            AxisPlacement::Center(Extent::Content),
            AxisPlacement::End(Extent::Content),
        )
        .exclusive_zone(ExclusiveZone::IgnoreOthers)
        .background_blur(BackgroundBlur::Backdrops)
        .shape(reach(&readings.dock, &pointer))
        .admitted_to_focus_grab(overview.focus_grab());
    let (dock, actions, overview) = (readings.dock.clone(), actions.clone(), overview.clone());
    Layer::new(surface, move |ui| {
        if let Some(shown) = dock.get() {
            compose(ui, &shown, &pointer, &actions, &overview);
        }
    })
}

fn reach(dock: &State<Option<ShownDock>>, pointer: &State<InteractionState>) -> WindowShape {
    let (dock, pointer) = (dock.clone(), pointer.clone());
    let shape = WindowShape::rounded_rect(move |size| {
        let revealed =
            dock.with(|dock| (dock.as_ref()).is_none_or(|dock| is_revealed(dock, &pointer)));
        let height = if revealed {
            size.height
        } else {
            REVEALING_EDGE
        };
        let top = size.height - height;
        Some((Rect::new(Dp::ZERO, top, size.width, height), Dp::ZERO))
    });
    shape.input_only()
}

fn is_revealed(dock: &ShownDock, pointer: &State<InteractionState>) -> bool {
    !dock.window_beneath_shown
        || pointer.with(|interaction| interaction.pointer.is_hovered_within())
}

fn compose(
    ui: &mut Ui,
    dock: &ShownDock,
    pointer: &State<InteractionState>,
    actions: &Actions,
    overview: &Overview,
) {
    let hidden_by = if is_revealed(dock, pointer) {
        Dp::ZERO
    } else {
        HEIGHT + EDGE_GAP
    };
    let slide = ui
        .animate(
            "slide",
            Point::new(Dp::ZERO, hidden_by),
            glass::opening_motion(),
        )
        .inspect_err(|failure| log::warn!("the dock cannot slide: {failure}"))
        .ok();
    let pill = Modifier::new()
        .height(HEIGHT)
        .material(
            glass::bar(WindowActivation::Active, HEIGHT),
            Corners::all(HEIGHT / 4.0),
        )
        .padding_xy(SIDE_PADDING, Dp::ZERO)
        .gap(PADDING)
        .align_items(Align::Center);
    let sliding = match slide {
        Some(slide) => Modifier::new().animated_offset(slide),
        None => Modifier::new(),
    };
    let reach = Modifier::new()
        .insets(Insets {
            bottom: EDGE_GAP,
            ..Insets::default()
        })
        .track_interaction(pointer.clone());
    ui.column(reach, |ui| {
        ui.column(sliding, |ui| {
            ui.row(pill, |ui| {
                for shown in &dock.tiles {
                    tile::compose(ui, shown, actions);
                }
                compose_separator(ui);
                compose_launcher(ui, actions, overview.is_open());
            });
        });
    });
}

fn compose_separator(ui: &mut Ui) {
    ui.row(Modifier::new().padding_xy(PADDING, Dp::ZERO), |ui| {
        let line = Modifier::new().background(tint::FAINT);
        ui.spacer(SEPARATOR_WIDTH, SEPARATOR_HEIGHT, line);
    });
}

fn compose_launcher(ui: &mut Ui, actions: &Actions, overview_shown: bool) {
    let launcher = BarButton {
        icon: icons::launcher(),
        name: "Applications",
        tint: if overview_shown {
            tint::ON_LIT
        } else {
            tint::SECONDARY
        },
        size: LAUNCHER,
    };
    let lit = Modifier::new().material(
        glass::lit(LAUNCHER.diameter),
        Corners::all(LAUNCHER.diameter / 2.0),
    );
    let look = if overview_shown { lit } else { Modifier::new() };
    let actions = actions.clone();
    button::compose(ui, launcher, look, move || {
        actions.toggle_overview();
    });
}
