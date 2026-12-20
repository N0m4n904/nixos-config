// SPDX-License-Identifier: GPL-3.0-only
use crate::{ShownMedia, UnlockScene, copy, icons};
use hyprland_glass::{self as glass, tint};
use hyprland_shell_data::media::MediaCommand;
use lavashell::prelude::*;

const WIDTH: Dp = Dp::new(760.0);
const ROUNDING: Dp = Dp::new(34.0);
const PADDING: Insets = Insets {
    left: Dp::new(26.0),
    right: Dp::new(26.0),
    top: Dp::new(22.0),
    bottom: Dp::new(22.0),
};
const GAP: Dp = Dp::new(24.0);
const ART: Dp = Dp::new(104.0);
const ART_ROUNDING: Dp = Dp::new(18.0);
const TITLE_SIZE: Sp = Sp::new(28.0);
const ARTIST_SIZE: Sp = Sp::new(23.0);
const CONTROL_GAP: Dp = Dp::new(14.0);
const CONTROL: Dp = Dp::new(64.0);
const CONTROL_ICON: Dp = Dp::new(30.0);
const ARTIST_SEPARATOR: &str = ", ";

#[derive(Clone, Copy)]
struct Control {
    icon: &'static Icon,
    name: &'static str,
    command: MediaCommand,
    main: bool,
}

pub fn compose(ui: &mut Ui, scene: &UnlockScene, gap_above: Dp) {
    let Some(ShownMedia { playing, art }) = scene.media.get() else {
        return;
    };
    ui.spacer(Dp::ZERO, gap_above, Modifier::new());
    let card = Modifier::new()
        .width(WIDTH)
        .material(
            glass::card(ART + PADDING.top + PADDING.bottom),
            Corners::all(ROUNDING),
        )
        .insets(PADDING)
        .gap(GAP)
        .align_items(Align::Center);
    ui.row(card, |ui| {
        match art {
            Some(art) => {
                let fit = ImageFit::Cover(ImagePlacement::default());
                let picture = Modifier::new().clip(Corners::all(ART_ROUNDING));
                ui.image(art, Size::new(ART, ART), fit, picture);
            }
            None => ui.spacer(
                ART,
                ART,
                Modifier::new().material(glass::field(), Corners::all(ART_ROUNDING)),
            ),
        }
        ui.column(Modifier::new().weight(1.0), |ui| {
            let title = Modifier::new()
                .max_lines(1)
                .font_size(TITLE_SIZE)
                .font_weight(FontWeight::BOLD)
                .color(tint::TEXT);
            ui.text(playing.title.as_str(), title);
            let artists = Modifier::new()
                .max_lines(1)
                .font_size(ARTIST_SIZE)
                .color(tint::SECONDARY);
            ui.text(playing.artists.join(ARTIST_SEPARATOR), artists);
        });
        let controls = [
            playing.can_go_previous.then_some(Control {
                icon: icons::previous(),
                name: copy::PREVIOUS,
                command: MediaCommand::Previous,
                main: false,
            }),
            Some(Control {
                icon: icons::playback(playing.playback),
                name: copy::PLAY_OR_PAUSE,
                command: MediaCommand::TogglePlaying,
                main: true,
            }),
            playing.can_go_next.then_some(Control {
                icon: icons::next(),
                name: copy::NEXT,
                command: MediaCommand::Next,
                main: false,
            }),
        ];
        ui.row(Modifier::new().gap(CONTROL_GAP), |ui| {
            for control in controls.into_iter().flatten() {
                compose_control(ui, scene, control);
            }
        });
    });
}

fn compose_control(ui: &mut Ui, scene: &UnlockScene, control: Control) {
    let (material, tint) = if control.main {
        (glass::lit(CONTROL), tint::ON_LIT)
    } else {
        (glass::button(CONTROL), tint::TEXT)
    };
    let button = Modifier::new()
        .material(material, Corners::all(CONTROL / 2.0))
        .padding((CONTROL - CONTROL_ICON) / 2.0)
        .accessible_name(control.name)
        .color(tint);
    let options = IconOptions {
        size: Some(CONTROL_ICON),
        ..IconOptions::default()
    };
    let actions = scene.actions.clone();
    let command = control.command;
    ui.icon_button(control.icon, options, button, move || {
        (actions.control_media)(command);
    });
}
