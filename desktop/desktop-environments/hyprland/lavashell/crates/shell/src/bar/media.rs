// SPDX-License-Identifier: GPL-3.0-only
use super::GAP;
use super::button::{self, BarButton};
use crate::actions::Actions;
use crate::sources::ShownMedia;
use crate::{format, icons};
use hyprland_glass::{tint, type_size};
use hyprland_shell_data::media::{LoopStatus, MediaCommand, NowPlaying};
use lavashell::prelude::*;

const CONTROL_GAP: Dp = Dp::new(2.0);
const ART_SIZE: Dp = Dp::new(20.0);
const ART_ROUNDING: Dp = Dp::new(4.0);
const TITLE_WIDTH: Dp = Dp::new(220.0);

pub fn compose(ui: &mut Ui, media: &State<Option<ShownMedia>>, actions: &Actions) {
    let Some(ShownMedia { playing, art }) = media.get() else {
        return;
    };
    let row = Modifier::new()
        .gap(CONTROL_GAP)
        .align_items(Align::Center)
        .insets(Insets {
            right: GAP,
            ..Insets::default()
        });
    ui.row(row, |ui| {
        if let Some(art) = art {
            let picture = Modifier::new().clip(Corners::all(ART_ROUNDING));
            let size = Size::new(ART_SIZE, ART_SIZE);
            ui.image(
                art,
                size,
                ImageFit::Cover(ImagePlacement::default()),
                picture,
            );
        }
        let title = Modifier::new()
            .padding_xy(GAP, Dp::ZERO)
            .max_width(TITLE_WIDTH)
            .max_lines(1)
            .font_size(type_size::CAPTION)
            .color(tint::SECONDARY);
        ui.text(format::now_playing(&playing), title);
        for (control, command) in controls(&playing) {
            let actions = actions.clone();
            button::compose(ui, control, Modifier::new(), move || actions.media(command));
        }
    });
}

fn controls(playing: &NowPlaying) -> Vec<(BarButton, MediaCommand)> {
    let mut controls = Vec::new();
    if playing.can_go_previous {
        controls.push((
            control(icons::previous(), "Previous", tint::SECONDARY),
            MediaCommand::Previous,
        ));
    }
    controls.push((
        control(
            icons::playback(playing.playback),
            "Play or pause",
            tint::TEXT,
        ),
        MediaCommand::TogglePlaying,
    ));
    if playing.can_go_next {
        controls.push((
            control(icons::next(), "Next", tint::SECONDARY),
            MediaCommand::Next,
        ));
    }
    if let Some(status) = playing.loop_status {
        let tint = if status == LoopStatus::None {
            tint::MUTED
        } else {
            tint::BLUE
        };
        controls.push((
            control(icons::loop_status(status), "Repeat", tint),
            MediaCommand::CycleLoop,
        ));
    }
    if let Some(shuffle) = playing.shuffle {
        let tint = if shuffle { tint::BLUE } else { tint::MUTED };
        controls.push((
            control(icons::shuffle(), "Shuffle", tint),
            MediaCommand::ToggleShuffle,
        ));
    }
    controls
}

fn control(icon: &'static Icon, name: &'static str, tint: Color) -> BarButton {
    BarButton {
        icon,
        name,
        tint,
        size: button::MEDIA,
    }
}
