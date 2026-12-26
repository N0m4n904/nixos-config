// SPDX-License-Identifier: GPL-3.0-only
use super::Opener;
use super::shown::ShownWindow;
use super::{close_button, window_picture};
use crate::window_commands::WindowCommand;
use hyprland_app_tile::{Ground, item_look};
use hyprland_glass::{tint, type_size};
use lavashell::prelude::*;
use std::iter;

const THUMBNAIL: Size = Size::new(Dp::new(240.0), Dp::new(135.0));
const PADDING: Dp = Dp::new(12.0);
const ROUNDING: Dp = Dp::new(20.0);
const CONTENT_GAP: Dp = Dp::new(16.0);
const TEXT_WIDTH: Dp = Dp::new(280.0);
const TEXT_GAP: Dp = Dp::new(4.0);
const TITLE_SIZE: Sp = Sp::new(14.0);
const TITLE_LINES: usize = 2;
const ICON: Dp = Dp::new(18.0);
const ICON_GAP: Dp = Dp::new(6.0);
const GAP: Dp = Dp::new(12.0);
pub const CARD: Size = Size::new(
    Dp::new(THUMBNAIL.width.get() + CONTENT_GAP.get() + TEXT_WIDTH.get() + 2.0 * PADDING.get()),
    Dp::new(THUMBNAIL.height.get() + 2.0 * PADDING.get()),
);

pub struct WindowResults<'a> {
    pub windows: &'a [&'a ShownWindow],
    pub selected: Option<usize>,
    pub scroll: &'a ScrollState,
}

pub fn span_of(index: usize) -> Option<(Dp, Dp)> {
    let start = (CARD.width + GAP) * f64::from(u32::try_from(index).ok()?);
    Some((start, start + CARD.width))
}

pub fn width(cards: usize) -> Dp {
    let cards_width: Dp = iter::repeat_n(CARD.width, cards).sum();
    let gaps: Dp = iter::repeat_n(GAP, cards.saturating_sub(1)).sum();
    cards_width + gaps
}

pub fn compose(ui: &mut Ui, results: &WindowResults<'_>, opener: &Opener) {
    let strip = Modifier::new().fill_max_width().gap(GAP);
    ui.scroll(results.scroll.clone(), strip, |ui| {
        for (index, window) in results.windows.iter().enumerate() {
            ui.key(window.address, Modifier::new(), |ui| {
                compose_card(ui, window, results.selected == Some(index), opener);
            });
        }
    });
}

fn source_of(window: &ShownWindow) -> String {
    match &window.monitor {
        Some(monitor) => format!("{} · {monitor}", window.app_name),
        None => window.app_name.clone(),
    }
}

fn compose_card(ui: &mut Ui, window: &ShownWindow, selected: bool, opener: &Opener) {
    let (opening, command) = (opener.clone(), WindowCommand::BringToFront(window.address));
    let pointer = ui.state("pointer", InteractionState::default);
    let hovered = pointer.with(|interaction| interaction.pointer.is_hovered_within());
    let card = item_look(CARD.height, ROUNDING, selected, Ground::Dark)
        .size(CARD.width, CARD.height)
        .padding(PADDING)
        .gap(CONTENT_GAP)
        .align_items(Align::Center)
        .accessible_name(window.title.clone())
        .track_interaction(pointer)
        .on_activate(move |_| opening.open(command.clone()));
    ui.row(card, |ui| {
        let closing = &opener.actions;
        close_button::compose_over(ui, window.address, THUMBNAIL, hovered, closing, |ui| {
            window_picture::compose(ui, window, THUMBNAIL);
        });
        ui.column(Modifier::new().width(TEXT_WIDTH).gap(TEXT_GAP), |ui| {
            let title = Modifier::new()
                .max_lines(TITLE_LINES)
                .font_size(TITLE_SIZE)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(tint::TEXT);
            ui.text(window.title.clone(), title);
            ui.row(
                Modifier::new().gap(ICON_GAP).align_items(Align::Center),
                |ui| {
                    window_picture::compose_app_icon(ui, window, ICON);
                    let app = Modifier::new()
                        .max_lines(1)
                        .font_size(type_size::BODY)
                        .color(tint::SECONDARY);
                    ui.text(source_of(window), app);
                },
            );
        });
    });
}
