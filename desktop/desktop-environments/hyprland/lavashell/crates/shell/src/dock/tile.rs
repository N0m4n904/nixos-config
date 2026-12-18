// SPDX-License-Identifier: GPL-3.0-only
use super::arrangement::RunningMark;
use super::shown::ShownTile;
use crate::actions::Actions;
use crate::bar::button;
use hyprland_glass::tint;
use lavashell::prelude::*;

pub const ICON: Dp = Dp::new(48.0);
pub const SIDE: Dp = Dp::new(60.0);
const MARK_ROOM: Dp = Dp::new((SIDE.get() - ICON.get()) / 2.0);
const DOT: Size = Size::new(Dp::new(5.0), Dp::new(3.0));
const WIDE_DOT: Size = Size::new(Dp::new(12.0), Dp::new(3.0));
const HOLLOW_DOT: Size = Size::new(Dp::new(7.0), Dp::new(4.0));
const HOLLOW_DOT_LINE: Dp = Dp::new(1.0);

pub fn compose(ui: &mut Ui, shown: &ShownTile, actions: &Actions) {
    let ShownTile { tile, icon } = shown;
    let command = tile.command_on_press();
    let actions = actions.clone();
    let slot = Modifier::new()
        .size(SIDE, SIDE)
        .align_items(Align::Center)
        .state_styles(button::hover_glass(SIDE))
        .accessible_name(tile.app.name.clone())
        .on_activate(move |_| actions.window(command.clone()));
    ui.column(slot, |ui| {
        ui.spacer(Dp::ZERO, MARK_ROOM, Modifier::new());
        match icon {
            Some(icon) => ui.image(
                icon.clone(),
                Size::new(ICON, ICON),
                ImageFit::Contain(ImagePlacement::default()),
                Modifier::new(),
            ),
            None => ui.spacer(ICON, ICON, Modifier::new()),
        }
        let mark_room = Modifier::new().height(MARK_ROOM).align_items(Align::Center);
        ui.column(mark_room, |ui| compose_mark(ui, tile.running_mark()));
    });
}

fn compose_mark(ui: &mut Ui, mark: RunningMark) {
    let filled = |size: Size| {
        let corners = Corners::all(size.height / 2.0);
        (size, Modifier::new().background(tint::ACCENT).clip(corners))
    };
    let (size, look) = match mark {
        RunningMark::None => return,
        RunningMark::Dot => filled(DOT),
        RunningMark::WideDot => filled(WIDE_DOT),
        RunningMark::HollowDot => (
            HOLLOW_DOT,
            Modifier::new().border(
                tint::ACCENT,
                HOLLOW_DOT_LINE,
                Corners::all(HOLLOW_DOT.height / 2.0),
            ),
        ),
    };
    ui.spacer(Dp::ZERO, (MARK_ROOM - size.height) / 2.0, Modifier::new());
    ui.spacer(size.width, size.height, look);
}
