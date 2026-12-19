// SPDX-License-Identifier: GPL-3.0-only
use super::Opener;
use super::item_look::item_look;
use super::layout::{self, RowRoom};
use super::shown::ShownWindow;
use super::window_picture;
use crate::window_commands::WindowCommand;
use hyprland_glass::{tint, type_size};
use lavashell::prelude::*;

const GAP: Dp = Dp::new(16.0);
const PADDING: Dp = Dp::new(8.0);
const ROUNDING: Dp = Dp::new(18.0);
const CAPTION_GAP: Dp = Dp::new(8.0);
const CAPTION_HEIGHT: Dp = Dp::new(20.0);
const ICON: Dp = Dp::new(20.0);
const ICON_GAP: Dp = Dp::new(6.0);

pub struct WindowRow<'a> {
    pub windows: &'a [&'a ShownWindow],
    pub selected: Option<usize>,
    pub width: Dp,
    pub tallest: Dp,
}

pub fn compose(ui: &mut Ui, row: &WindowRow<'_>, opener: &Opener) {
    let aspects: Vec<f64> = (row.windows.iter())
        .map(|window| layout::aspect(window.size))
        .collect();
    let room = RowRoom {
        width: row.width,
        gap: GAP,
        frame: PADDING * 2.0,
        tallest: row.tallest,
    };
    let height = layout::picture_height(&aspects, room);
    ui.row(Modifier::new().gap(GAP), |ui| {
        for (index, (window, aspect)) in row.windows.iter().zip(aspects).enumerate() {
            let picture = Size::new(height * aspect, height);
            ui.key(window.address, Modifier::new(), |ui| {
                compose_window(ui, window, picture, row.selected == Some(index), opener);
            });
        }
    });
}

fn compose_window(
    ui: &mut Ui,
    window: &ShownWindow,
    picture: Size,
    selected: bool,
    opener: &Opener,
) {
    let (opening, command) = (opener.clone(), WindowCommand::Focus(window.address));
    let item_height = picture.height + CAPTION_GAP + CAPTION_HEIGHT + PADDING * 2.0;
    let item = item_look(item_height, ROUNDING, selected)
        .padding(PADDING)
        .gap(CAPTION_GAP)
        .accessible_name(window.title.clone())
        .on_activate(move |_| opening.open(command.clone()));
    ui.column(item, |ui| {
        window_picture::compose(ui, window, picture);
        let caption = Modifier::new()
            .width(picture.width)
            .height(CAPTION_HEIGHT)
            .gap(ICON_GAP)
            .align_items(Align::Center);
        ui.row(caption, |ui| {
            window_picture::compose_app_icon(ui, window, ICON);
            let title = Modifier::new()
                .weight(1.0)
                .max_lines(1)
                .font_size(type_size::BODY)
                .color(tint::TEXT);
            ui.text(window.title.clone(), title);
        });
    });
}
