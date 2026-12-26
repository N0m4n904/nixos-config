// SPDX-License-Identifier: GPL-3.0-only
use super::Opener;
use super::shown::ShownWindow;
use super::spread::{CAPTION, Spread};
use super::{close_button, window_picture};
use crate::actions::Actions;
use crate::sources::window_pictures::WantedPicture;
use crate::window_commands::WindowCommand;
use hyprland_glass::{tint, type_size};
use hyprland_shell_data::window_capture::PictureBounds;
use lavashell::prelude::*;
use num_traits::ToPrimitive;
use std::num::NonZeroU32;

pub const SIDE_MARGIN: Dp = Dp::new(120.0);
const RING: Dp = Dp::new(2.0);
const RING_GAP: Dp = Dp::new(2.0);
const CAPTION_GAP: Dp = Dp::new(12.0);
const CAPTION_OVERHANG: Dp = Dp::new(20.0);
const ICON: Dp = Dp::new(18.0);
const ICON_GAP: Dp = Dp::new(6.0);

pub struct WindowSpread<'a> {
    pub windows: &'a [&'a ShownWindow],
    pub spread: &'a Spread,
    pub area: Size,
    pub selected: Option<usize>,
}

pub fn spread_of(windows: &[&ShownWindow], area: Size) -> Spread {
    let sizes: Vec<_> = windows.iter().map(|window| window.size).collect();
    Spread::of(&sizes, area)
}

impl WindowSpread<'_> {
    pub fn request_pictures(&self, ui: &mut Ui, actions: &Actions) {
        let density = ui.viewport().density;
        let wanted: Vec<_> = (self.windows.iter().zip(self.spread.pictures()))
            .filter(|(window, _)| window.reaches_onto_monitor)
            .filter_map(|(window, picture)| {
                Some(WantedPicture {
                    window: window.address,
                    bounds: PictureBounds {
                        width: whole_pixels(density.to_px(picture.width))?,
                        height: whole_pixels(density.to_px(picture.height))?,
                    },
                })
            })
            .collect();
        let requested = ui.state("requested pictures", Vec::new);
        if requested.peek_with(|requested| *requested != wanted) {
            requested.set(wanted.clone());
            actions.picture_windows(wanted);
        }
    }

    pub fn compose(&self, ui: &mut Ui, opener: &Opener) {
        let area = Modifier::new().size(self.area.width, self.area.height);
        ui.stack(area, |ui| {
            for (index, (window, picture)) in
                (self.windows.iter().zip(self.spread.pictures())).enumerate()
            {
                ui.key(window.address, Modifier::new(), |ui| {
                    compose_window(ui, window, picture, self.selected == Some(index), opener);
                });
            }
        });
    }
}

fn whole_pixels(length: Px) -> Option<NonZeroU32> {
    let pixels = length.get().ceil();
    NonZeroU32::new(pixels.to_u32()?)
}

fn compose_window(
    ui: &mut Ui,
    window: &ShownWindow,
    picture: Rect,
    selected: bool,
    opener: &Opener,
) {
    let (opening, command) = (opener.clone(), WindowCommand::BringToFront(window.address));
    let label = window.label();
    let pointer = ui.state("pointer", InteractionState::default);
    let hovered = pointer.with(|interaction| interaction.pointer.is_hovered_within());
    let placed = Modifier::new()
        .offset(picture.x - CAPTION_OVERHANG, picture.y)
        .size(
            picture.width + CAPTION_OVERHANG * 2.0,
            picture.height + CAPTION,
        )
        .gap(CAPTION_GAP)
        .align_items(Align::Center)
        .accessible_name(label.clone())
        .track_interaction(pointer)
        .on_activate(move |_| opening.open(command.clone()));
    ui.column(placed, |ui| {
        let corners = Corners::all(window_picture::ROUNDING);
        let ring = if selected {
            Modifier::new().outline(tint::ACCENT, RING, corners, RING_GAP)
        } else {
            Modifier::new()
        };
        ui.column(ring, |ui| {
            let size = Size::new(picture.width, picture.height);
            let closing = &opener.actions;
            close_button::compose_over(ui, window.address, size, hovered, closing, |ui| {
                window_picture::compose(ui, window, size);
            });
        });
        let caption = Modifier::new().gap(ICON_GAP).align_items(Align::Center);
        ui.row(caption, |ui| {
            window_picture::compose_app_icon(ui, window, ICON);
            let title = Modifier::new()
                .weight_up_to(1.0)
                .max_lines(1)
                .font_size(type_size::BODY)
                .font_weight(FontWeight::MEDIUM)
                .color(tint::TEXT);
            ui.text(label, title);
        });
    });
}
