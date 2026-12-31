// SPDX-License-Identifier: GPL-3.0-only
use crate::actions::Actions;
use crate::icons;
use hyprland_glass::{self as glass, tint};
use hyprland_shell_data::quantity::Fraction;
use hyprland_shell_data::volume::{DefaultVolume, Volume, VolumeCommand};
use lavashell::prelude::*;

const HEIGHT: Dp = Dp::new(40.0);
const ROUNDING: Dp = Dp::new(20.0);
const ICON: Dp = Dp::new(18.0);
const ICON_PADDING: Dp = Dp::new(14.0);
const NAME: &str = "Volume";
const LEFT_ICON_LIT_FROM: f64 = 0.08;
const RIGHT_ICON_LIT_FROM: f64 = 0.92;

pub fn compose(ui: &mut Ui, volume: &State<Option<DefaultVolume>>, actions: &Actions) {
    let Some(shown) = volume.with(|volume| output_volume(volume.as_ref())) else {
        return;
    };
    let track_width = ui.state("volume-track-width", || Dp::ZERO);
    let reader = volume.clone();
    let value =
        move || reader.peek_with(|volume| output_volume(volume.as_ref()).map_or(0.0, slider_share));
    let setting = actions.clone();
    let change = move |unit| match Fraction::from_unit(unit) {
        Some(share) => setting.volume(VolumeCommand::Set(share)),
        None => log::warn!("the volume slider reported {unit}, which is no share of full volume"),
    };
    let muting = actions.clone();
    let track = Modifier::new()
        .fill_max_width()
        .height(HEIGHT)
        .material(glass::card(HEIGHT), Corners::all(ROUNDING))
        .accessible_name(NAME)
        .on_context(move |_| muting.volume(VolumeCommand::ToggleMute));
    ui.slider(value, None, track, change, |ui, _| {
        compose_fill(ui, shown, &track_width);
    });
}

fn compose_fill(ui: &mut Ui, shown: Volume, track_width: &State<Dp>) {
    let share = slider_share(shown);
    let fill = if shown.muted {
        glass::button(HEIGHT)
    } else {
        glass::lit(HEIGHT)
    };
    let measured = track_width.clone();
    let whole = Modifier::new()
        .fill_max_width()
        .height(HEIGHT)
        .on_measure(move |size| measured.set_if_changed(size.width));
    ui.stack(whole, |ui| {
        let filled_width = (track_width.get() * share).max(HEIGHT);
        let filled = Modifier::new().material(fill, Corners::all(ROUNDING));
        ui.spacer(filled_width, HEIGHT, filled);
        let ends = Modifier::new()
            .fill_max_width()
            .height(HEIGHT)
            .padding_xy(ICON_PADDING, Dp::ZERO)
            .align_items(Align::Center);
        ui.row(ends, |ui| {
            compose_end(
                ui,
                icons::volume(Some(shown)),
                share > LEFT_ICON_LIT_FROM && !shown.muted,
            );
            ui.space(Modifier::new());
            compose_end(
                ui,
                icons::loud_volume(),
                share > RIGHT_ICON_LIT_FROM && !shown.muted,
            );
        });
    });
}

fn compose_end(ui: &mut Ui, icon: &'static Icon, on_fill: bool) {
    let ink = if on_fill {
        tint::ON_LIT
    } else {
        tint::SECONDARY
    };
    let options = IconOptions {
        size: Some(ICON),
        ..IconOptions::default()
    };
    ui.icon(icon, options, Modifier::new().color(ink));
}

fn slider_share(volume: Volume) -> f64 {
    (volume.percent() / 100.0).min(1.0)
}

fn output_volume(volume: Option<&DefaultVolume>) -> Option<Volume> {
    volume.and_then(DefaultVolume::volume)
}
