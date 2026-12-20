// SPDX-License-Identifier: GPL-3.0-only
use super::{OpenPanels, Panel, audio, bluetooth, clipboard, network, quick_settings};
use crate::actions::Actions;
use crate::readings::Readings;
use hyprland_glass as glass;
use lavashell::prelude::*;

const NAMESPACE: &str = "hyprland-shell-panels";
const WIDTH: Dp = Dp::new(320.0);
const GAP: Dp = Dp::new(8.0);
const PADDING: Dp = Dp::new(12.0);
const ROUNDING: Dp = Dp::new(22.0);
const SCREEN_GAP: FiniteDp = constant!(FiniteDp::try_new(GAP));

type PanelContent = fn(&mut Ui, &Readings, &Actions);

struct HostedPanel {
    panel: Panel,
    content: PanelContent,
}

const STACKED_LEFT_TO_RIGHT: [HostedPanel; 5] = [
    HostedPanel {
        panel: Panel::Clipboard,
        content: clipboard::compose,
    },
    HostedPanel {
        panel: Panel::Bluetooth,
        content: bluetooth::compose,
    },
    HostedPanel {
        panel: Panel::Network,
        content: network::compose,
    },
    HostedPanel {
        panel: Panel::Audio,
        content: audio::compose,
    },
    HostedPanel {
        panel: Panel::QuickSettings,
        content: quick_settings::compose,
    },
];

pub fn focus_grab(open: &OpenPanels) -> FocusGrab {
    let (grabbed, cleared) = (open.clone(), open.clone());
    FocusGrab::new(move || grabbed.peek_any_open(), move || cleared.close_all())
}

pub fn layer(readings: &Readings, actions: &Actions, open: &OpenPanels, grab: FocusGrab) -> Layer {
    let shown = open.clone();
    let surface = LayerSurface::new(NAMESPACE)
        .layout_state(State::new(below_the_bar()))
        .background_blur(BackgroundBlur::Backdrops)
        // The bar shares this grab, and with follow_mouse Hyprland 0.57 hands it the
        // keyboard when the pointer crosses a window unless the panel's keyboard is
        // exclusive (InputManager.cpp, mouseMoveUnified, checked 2026-12-20).
        .exclusive_keyboard()
        .focus_grab(grab)
        .shown_when(move || shown.any_open());
    let (readings, actions, open) = (readings.clone(), actions.clone(), open.clone());
    Layer::new(surface, move |ui| compose(ui, &readings, &actions, &open))
}

fn below_the_bar() -> LayerLayout {
    LayerLayout {
        margins: LayerMargins {
            top: SCREEN_GAP,
            right: SCREEN_GAP,
            ..LayerMargins::default()
        },
        horizontal: AxisPlacement::End(Extent::Content),
        vertical: AxisPlacement::Start(Extent::Content),
        exclusive_zone: ExclusiveZone::Reserve(NonNegativeDp::ZERO),
    }
}

fn compose(ui: &mut Ui, readings: &Readings, actions: &Actions, open: &OpenPanels) {
    let closing = open.clone();
    ui.on_shortcut(Shortcut::key(Key::Escape), move || closing.close_all());
    ui.row(Modifier::new().gap(GAP).align_items(Align::Start), |ui| {
        for hosted in STACKED_LEFT_TO_RIGHT
            .iter()
            .filter(|hosted| open.is_open(hosted.panel))
        {
            compose_panel(ui, hosted, readings, actions);
        }
    });
}

fn compose_panel(ui: &mut Ui, hosted: &HostedPanel, readings: &Readings, actions: &Actions) {
    let slide = ui
        .animate_presence(
            hosted.panel,
            Point::new(Dp::ZERO, Dp::ZERO),
            Point::new(WIDTH + GAP, Dp::ZERO),
            glass::opening_motion(),
        )
        .inspect_err(|failure| log::warn!("the {:?} panel cannot slide: {failure}", hosted.panel))
        .ok();
    let sliding = slide.map_or_else(Modifier::new, |slide| {
        Modifier::new().animated_offset(slide)
    });
    let card = Modifier::new()
        .width(WIDTH)
        .material(
            glass::bar(WindowActivation::Active, WIDTH),
            Corners::all(ROUNDING),
        )
        .padding(PADDING)
        .gap(PADDING);
    ui.key(hosted.panel, Modifier::new(), |ui| {
        ui.column(sliding, |ui| {
            ui.column(card, |ui| (hosted.content)(ui, readings, actions));
        });
    });
}
