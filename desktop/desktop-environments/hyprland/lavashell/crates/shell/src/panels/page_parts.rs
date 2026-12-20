// SPDX-License-Identifier: GPL-3.0-only
mod controls;
mod facts;

pub use controls::{
    Pill, PillLook, compose_pill_button, compose_scan_button, compose_switch, field_frame,
    field_text, field_well,
};
pub use facts::{Fact, compose_facts};

use crate::icons;
use hyprland_glass::{self as glass, tint, type_size};
use lavashell::prelude::*;

const TITLE_SIZE: Sp = Sp::new(15.0);
const HEADER_HEIGHT: Dp = Dp::new(26.0);
const BACK_DIAMETER: Dp = Dp::new(26.0);
const BACK_ICON: Dp = Dp::new(14.0);
const ROW_HEIGHT: Dp = Dp::new(52.0);
const ROW_ROUNDING: Dp = Dp::new(18.0);
const ROW_LEFT: Dp = Dp::new(8.0);
const ROW_RIGHT: Dp = Dp::new(12.0);
const ROW_GAP: Dp = Dp::new(10.0);
const ROW_ICON_DIAMETER: Dp = Dp::new(32.0);
const ROW_ICON: Dp = Dp::new(16.0);
const MARK_ICON: Dp = Dp::new(10.0);
const END_ICON: Dp = Dp::new(14.0);
const LABEL_HEIGHT: Dp = Dp::new(24.0);
pub const INSET: Dp = Dp::new(4.0);
const NOTE_HEIGHT: Dp = Dp::new(60.0);
const SUMMARY_ICON_DIAMETER: Dp = Dp::new(28.0);
const CODE_SIZE: Sp = Sp::new(26.0);
const BACK: &str = "Back";
const SEPARATOR: &str = "•";
const DETAIL_GAP: Dp = Dp::new(4.0);

pub struct GlassRow<'a> {
    pub icon: &'static Icon,
    pub lit: bool,
    pub name: &'a str,
    pub detail: Option<String>,
    pub level: Option<TintedText>,
    pub mark: Option<&'static Icon>,
    pub end: RowEnd,
}

pub struct TintedText {
    pub text: String,
    pub ink: Color,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RowEnd {
    Opens,
    Checked,
    CheckedOpens,
    Linked,
    Nothing,
}

pub fn compose_title(ui: &mut Ui, title: &str) {
    ui.row(header_line(), |ui| compose_title_text(ui, title));
}

pub fn compose_page_header(
    ui: &mut Ui,
    title: &str,
    subtitle: Option<&str>,
    back: impl FnMut() + 'static,
) {
    ui.row(header_line().gap(Dp::new(8.0)), |ui| {
        let circle = Modifier::new()
            .material(
                glass::button(BACK_DIAMETER),
                Corners::all(BACK_DIAMETER / 2.0),
            )
            .padding((BACK_DIAMETER - BACK_ICON) / 2.0)
            .accessible_name(BACK)
            .color(tint::SECONDARY);
        ui.icon_button(icons::back(), sized(BACK_ICON), circle, back);
        ui.column(Modifier::new().weight(1.0), |ui| {
            compose_title_text(ui, title);
            if let Some(subtitle) = subtitle {
                ui.text(subtitle, caption(tint::SECONDARY).max_lines(1));
            }
        });
    });
}

fn header_line() -> Modifier {
    Modifier::new()
        .fill_max_width()
        .min_size(Dp::ZERO, HEADER_HEIGHT)
        .padding_xy(Dp::new(2.0), Dp::ZERO)
        .align_items(Align::Center)
}

fn compose_title_text(ui: &mut Ui, title: &str) {
    let text = Modifier::new()
        .max_lines(1)
        .font_size(TITLE_SIZE)
        .font_weight(FontWeight::SEMI_BOLD)
        .color(tint::TEXT);
    ui.text(title, text);
}

pub fn compose_row_button(ui: &mut Ui, row: &GlassRow<'_>, press: impl FnMut() + 'static) {
    let button = row_frame().accessible_name(row.name);
    ui.button(button, press, |ui| {
        let line = Modifier::new()
            .fill_max_width()
            .fill_max_height()
            .gap(ROW_GAP)
            .align_items(Align::Center);
        ui.row(line, |ui| compose_row_content(ui, row));
    });
}

pub fn compose_row(ui: &mut Ui, row: &GlassRow<'_>) {
    ui.row(row_frame().gap(ROW_GAP).align_items(Align::Center), |ui| {
        compose_row_content(ui, row);
    });
}

fn row_frame() -> Modifier {
    Modifier::new()
        .fill_max_width()
        .height(ROW_HEIGHT)
        .material(glass::card(ROW_HEIGHT), Corners::all(ROW_ROUNDING))
        .insets(Insets {
            left: ROW_LEFT,
            right: ROW_RIGHT,
            ..Insets::default()
        })
}

fn compose_row_content(ui: &mut Ui, row: &GlassRow<'_>) {
    compose_round_icon(ui, row.icon, row.lit, ROW_ICON_DIAMETER);
    ui.column(Modifier::new().weight(1.0), |ui| {
        let name = Modifier::new()
            .max_lines(1)
            .font_size(type_size::BODY)
            .font_weight(FontWeight::MEDIUM)
            .color(tint::TEXT);
        ui.text(row.name, name);
        ui.row(Modifier::new().gap(DETAIL_GAP), |ui| {
            if let Some(detail) = &row.detail {
                ui.text(detail.clone(), caption(tint::SECONDARY).max_lines(1));
            }
            if let Some(level) = &row.level {
                ui.text(SEPARATOR, caption(tint::FAINT));
                ui.text(level.text.clone(), caption(level.ink).max_lines(1));
            }
        });
    });
    if let Some(mark) = row.mark {
        ui.icon(mark, sized(MARK_ICON), Modifier::new().color(tint::ACCENT));
    }
    let opens = (icons::submenu(), tint::MUTED);
    let checked = (icons::checked(), tint::ACCENT);
    let ends: &[(&'static Icon, Color)] = match row.end {
        RowEnd::Opens => &[opens],
        RowEnd::Checked => &[checked],
        RowEnd::CheckedOpens => &[checked, opens],
        RowEnd::Linked => &[(icons::paired(), tint::MUTED)],
        RowEnd::Nothing => &[],
    };
    for &(icon, ink) in ends {
        ui.icon(icon, sized(END_ICON), Modifier::new().color(ink));
    }
}

pub fn compose_summary(ui: &mut Ui, icon: &'static Icon, name: &str, detail: &str) {
    let line = Modifier::new()
        .fill_max_width()
        .padding_xy(INSET, Dp::new(2.0))
        .gap(Dp::new(8.0))
        .align_items(Align::Center);
    ui.row(line, |ui| {
        compose_round_icon(ui, icon, true, SUMMARY_ICON_DIAMETER);
        ui.column(Modifier::new().weight(1.0), |ui| {
            let name_text = Modifier::new()
                .max_lines(1)
                .font_size(type_size::BODY)
                .font_weight(FontWeight::MEDIUM)
                .color(tint::TEXT);
            ui.text(name, name_text);
            ui.text(detail, caption(tint::SECONDARY).max_lines(1));
        });
    });
}

pub fn compose_round_icon(ui: &mut Ui, icon: &'static Icon, lit: bool, diameter: Dp) {
    let (material, ink) = if lit {
        (glass::lit(diameter), tint::ON_LIT)
    } else {
        (glass::button(diameter), tint::TEXT)
    };
    let circle = Modifier::new()
        .material(material, Corners::all(diameter / 2.0))
        .padding((diameter - ROW_ICON) / 2.0)
        .color(ink);
    ui.icon(icon, sized(ROW_ICON), circle);
}

pub fn compose_section_label(ui: &mut Ui, label: &str, accessory: impl FnOnce(&mut Ui)) {
    let line = Modifier::new()
        .fill_max_width()
        .height(LABEL_HEIGHT)
        .padding_xy(INSET, Dp::ZERO)
        .align_items(Align::Center);
    ui.row(line, |ui| {
        let text = caption(tint::SECONDARY)
            .weight(1.0)
            .font_weight(FontWeight::SEMI_BOLD);
        ui.text(label, text);
        accessory(ui);
    });
}

pub fn compose_note(ui: &mut Ui, note: &str) {
    let area = Modifier::new()
        .fill_max_width()
        .height(NOTE_HEIGHT)
        .align_items(Align::Center);
    ui.row(area, |ui| {
        ui.space(Modifier::new());
        ui.text(note, caption(tint::MUTED));
        ui.space(Modifier::new());
    });
}

pub fn compose_centered(ui: &mut Ui, text: &str, look: Modifier) {
    ui.row(Modifier::new().fill_max_width(), |ui| {
        ui.space(Modifier::new());
        ui.text(text, look);
        ui.space(Modifier::new());
    });
}

pub fn code_text() -> Modifier {
    Modifier::new()
        .font_size(CODE_SIZE)
        .font_weight(FontWeight::SEMI_BOLD)
        .color(tint::TEXT)
}

pub fn compose_error(ui: &mut Ui, message: &str) {
    let text = caption(tint::ERROR).padding_xy(INSET, Dp::ZERO);
    ui.text(message, text);
}

pub fn caption(ink: Color) -> Modifier {
    Modifier::new().font_size(type_size::CAPTION).color(ink)
}

pub fn sized(size: Dp) -> IconOptions {
    IconOptions {
        size: Some(size),
        ..IconOptions::default()
    }
}
