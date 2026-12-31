// SPDX-License-Identifier: GPL-3.0-only
use crate::dock;
use crate::icons;
use crate::opening::{Opening, OpeningMotion};
use crate::readings::Readings;
use hyprland_glass::{self as glass, tint, type_size};
use hyprland_shell_data::volume::{DefaultVolume, OutputVolume};
use lavashell::prelude::*;

const NAMESPACE: &str = "hyprland-shell-volume";
const WIDTH: Dp = Dp::new(340.0);
const HEIGHT: Dp = Dp::new(60.0);
const SIDE_PADDING: Dp = Dp::new(22.0);
const ICON: Dp = Dp::new(22.0);
const ICON_GAP: Dp = Dp::new(14.0);
const NAME_SIZE: Sp = Sp::new(14.0);
const NAME_GAP: Dp = Dp::new(7.0);
const LINE_GAP: Dp = Dp::new(6.0);
const TRACK_HEIGHT: Dp = Dp::new(6.0);
const TRACK: Color = Color::rgba(0xff_ff_ff, 0x26);
const DOCK_GAP: Dp = Dp::new(16.0);
const ABOVE_DOCK: FiniteDp = constant!(FiniteDp::try_new(Dp::new(
    dock::ROOM.get() + DOCK_GAP.get()
)));
const CLOSED_SIZE: f64 = 0.96;
const GOXLR: &str = "GoXLR";
const MUTED: &str = "Muted";
const GOXLR_NOT_CONNECTED: &str = "GoXLR not connected";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupChange {
    Open,
    Close,
}

#[derive(Clone)]
pub struct VolumePopup(Opening);

impl VolumePopup {
    pub fn new() -> Self {
        Self(Opening::new())
    }

    pub fn take(&self, change: PopupChange) {
        match change {
            PopupChange::Open => self.0.open(),
            PopupChange::Close => self.0.close(),
        }
    }
}

pub fn layer(popup: &VolumePopup, readings: &Readings, output: &State<MonitorInfo>) -> Layer {
    let VolumePopup(opening) = popup.clone();
    let (shown, focused, output) = (opening.clone(), readings.clone(), output.clone());
    let surface = LayerSurface::new(NAMESPACE)
        .level(LayerLevel::Overlay)
        .layout_state(State::new(above_the_dock()))
        .background_blur(BackgroundBlur::Backdrops)
        .shape(untouchable())
        .shown_when(move || shown.is_on_screen() && focused.has_focus(&output));
    let volume = readings.volume.clone();
    Layer::new(surface, move |ui| {
        let motion = OpeningMotion::of(ui, &opening, CLOSED_SIZE);
        if let Some(volume) = volume.get() {
            compose(ui, &volume, motion);
        }
    })
}

fn above_the_dock() -> LayerLayout {
    LayerLayout {
        margins: LayerMargins {
            bottom: ABOVE_DOCK,
            ..LayerMargins::default()
        },
        horizontal: AxisPlacement::Center(Extent::Content),
        vertical: AxisPlacement::End(Extent::Content),
        exclusive_zone: ExclusiveZone::IgnoreOthers,
    }
}

fn untouchable() -> WindowShape {
    WindowShape::rounded_rect(|_| None)
        .input_only()
        .input_passthrough()
}

fn compose(ui: &mut Ui, volume: &DefaultVolume, motion: OpeningMotion) {
    let pill = Modifier::new()
        .width(WIDTH)
        .height(HEIGHT)
        .material(
            glass::bar(WindowActivation::Active, HEIGHT),
            Corners::all(HEIGHT / 2.0),
        )
        .padding_xy(SIDE_PADDING, Dp::ZERO)
        .gap(ICON_GAP)
        .align_items(Align::Center);
    ui.row(
        pill.then(motion.fade).then(motion.growth),
        |ui| match volume {
            DefaultVolume::Output(output) => compose_output(ui, output),
            DefaultVolume::GoxlrNotConnected => {
                compose_icon(ui, icons::app_audio(true), tint::AMBER);
                ui.text(GOXLR_NOT_CONNECTED, name_text());
            }
        },
    );
}

fn compose_output(ui: &mut Ui, output: &OutputVolume) {
    let volume = output.volume;
    let ink = if volume.muted {
        tint::ERROR
    } else {
        tint::TEXT
    };
    compose_icon(ui, icons::volume(Some(volume)), ink);
    let body = Modifier::new().weight(1.0).gap(LINE_GAP);
    ui.column(body, |ui| {
        let line = Modifier::new()
            .fill_max_width()
            .gap(NAME_GAP)
            .align_items(Align::Center);
        ui.row(line, |ui| {
            compose_name(ui, output);
            if volume.muted {
                ui.text(MUTED, side_text(ink));
            } else {
                ui.text(format!("{:.0} %", volume.percent()), side_text(ink));
            }
        });
        compose_track(ui, output);
    });
}

fn compose_name(ui: &mut Ui, output: &OutputVolume) {
    let names = Modifier::new()
        .weight(1.0)
        .gap(NAME_GAP)
        .align_items(Align::Center);
    ui.row(names, |ui| {
        let name = name_text().weight_up_to(1.0);
        ui.text(output.output.as_str(), name);
        if output.on_goxlr {
            ui.text(GOXLR, side_text(tint::SECONDARY));
        }
    });
}

fn compose_track(ui: &mut Ui, output: &OutputVolume) {
    let track_width = ui.state("track-width", || Dp::ZERO);
    let measured = track_width.clone();
    let track = Modifier::new()
        .fill_max_width()
        .height(TRACK_HEIGHT)
        .material(Material::new(TRACK), Corners::all(TRACK_HEIGHT / 2.0))
        .on_measure(move |size| measured.set_if_changed(size.width));
    let fill = if output.volume.muted {
        tint::MUTED
    } else {
        tint::TEXT
    };
    ui.row(track, |ui| {
        let filled = track_width.get() * (output.volume.percent() / 100.0).min(1.0);
        let bar = Modifier::new().material(Material::new(fill), Corners::all(TRACK_HEIGHT / 2.0));
        ui.spacer(filled, TRACK_HEIGHT, bar);
    });
}

fn compose_icon(ui: &mut Ui, icon: &'static Icon, ink: Color) {
    let options = IconOptions {
        size: Some(ICON),
        ..IconOptions::default()
    };
    ui.icon(icon, options, Modifier::new().color(ink));
}

fn name_text() -> Modifier {
    Modifier::new()
        .max_lines(1)
        .font_size(NAME_SIZE)
        .font_weight(FontWeight::SEMI_BOLD)
        .color(tint::TEXT)
}

fn side_text(ink: Color) -> Modifier {
    Modifier::new()
        .max_lines(1)
        .font_size(type_size::BODY)
        .color(ink)
}
