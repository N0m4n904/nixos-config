// SPDX-License-Identifier: GPL-3.0-only
use crate::{COLUMN_WIDTH, SessionGlance, ShownMedia, copy, icons, pane};
use hyprland_glass::{self as glass, PaneTint, tint};
use hyprland_shell_data::media::MediaCommand;
use lavashell::prelude::*;

const ROUNDING: Dp = Dp::new(18.0);
const PADDING: Insets = Insets {
    left: Dp::new(10.0),
    right: Dp::new(14.0),
    top: Dp::new(10.0),
    bottom: Dp::new(10.0),
};
const GAP: Dp = Dp::new(12.0);
const ART: Dp = Dp::new(40.0);
const ART_ROUNDING: Dp = Dp::new(10.0);
const TITLE_SIZE: Sp = Sp::new(15.0);
const ARTIST_SIZE: Sp = Sp::new(13.0);
const CONTROL_GAP: Dp = Dp::new(6.0);
const CONTROL: Dp = Dp::new(30.0);
const CONTROL_ICON: Dp = Dp::new(15.0);
const ARTIST_SEPARATOR: &str = ", ";

#[derive(Clone, Copy)]
struct Control {
    icon: &'static Icon,
    name: &'static str,
    command: MediaCommand,
    main: bool,
}

pub fn compose(ui: &mut Ui, glance: &SessionGlance, gap_above: Dp) {
    let Some(ShownMedia { playing, art }) = glance.media.get() else {
        return;
    };
    ui.spacer(Dp::ZERO, gap_above, Modifier::new());
    let height = ART + PADDING.top + PADDING.bottom;
    let at_first = Size::new(COLUMN_WIDTH, height);
    let card = pane::shaped(ui, Corners::all(ROUNDING), at_first, PaneTint::Clear)
        .width(COLUMN_WIDTH)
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
                .color(tint::SECONDARY_ON_PANE);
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
                compose_control(ui, glance, control);
            }
        });
    });
}

fn compose_control(ui: &mut Ui, glance: &SessionGlance, control: Control) {
    let (material, tint) = if control.main {
        (glass::lit(CONTROL), tint::ON_LIT)
    } else {
        (glass::button_on_pane(CONTROL), tint::TEXT)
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
    let control_media = glance.control_media.clone();
    let command = control.command;
    ui.icon_button(control.icon, options, button, move || {
        control_media(command);
    });
}
