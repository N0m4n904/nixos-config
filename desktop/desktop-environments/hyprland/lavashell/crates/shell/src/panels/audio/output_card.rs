// SPDX-License-Identifier: GPL-3.0-only
use crate::actions::Actions;
use crate::icons;
use hyprland_glass::{self as glass, tint, type_size};
use hyprland_shell_data::audio::{App, AppId, AudioCommand, Output, OutputId};
use lavashell::prelude::*;
use std::collections::BTreeSet;

const ROUNDING: Dp = Dp::new(18.0);
const HEADER_HEIGHT: Dp = Dp::new(44.0);
const ROW_HEIGHT: Dp = Dp::new(30.0);
const PICKER_TITLE_HEIGHT: Dp = Dp::new(24.0);
const OUTPUT_ICON_DIAMETER: Dp = Dp::new(32.0);
const OUTPUT_ICON: Dp = Dp::new(16.0);
const APP_ICON: Dp = Dp::new(13.0);
const EXPANDER_ICON: Dp = Dp::new(16.0);
const SEND_BACK_DIAMETER: Dp = Dp::new(22.0);
const SEND_BACK_ICON: Dp = Dp::new(12.0);
const BADGE_HEIGHT: Dp = Dp::new(14.0);
const BADGE_SIZE: Sp = Sp::new(9.0);
const GAP: Dp = Dp::new(8.0);
const HEADER_LEFT: Dp = Dp::new(8.0);
const RIGHT: Dp = Dp::new(12.0);
const APP_LEFT: Dp = Dp::new(48.0);
const PICKER_TITLE_LEFT: Dp = Dp::new(14.0);
const CARD_TOP: Dp = Dp::new(4.0);
const CARD_BOTTOM: Dp = Dp::new(6.0);
const DIVIDER_INSET: Dp = Dp::new(8.0);
const NAME_LINES: usize = 2;
const SET_DEFAULT_HEIGHT: Dp = Dp::new(22.0);
const DEFAULT_BADGE: &str = "default";
const SET_DEFAULT: &str = "Set default";
const UNKNOWN: &str = "Unknown";
const NO_APPS: &str = "No streams assigned";
const PICKER_TITLE: &str = "Assign stream";
const NOTHING_TO_ASSIGN: &str = "No available streams";
const SEND_BACK: &str = "Back to the default output";

pub struct OutputCard<'a> {
    pub output: &'a Output,
    pub every_output: &'a [Output],
    pub default_output: Option<OutputId>,
    pub expanded: &'a State<BTreeSet<OutputId>>,
}

pub fn compose(ui: &mut Ui, card: &OutputCard<'_>, actions: &Actions) {
    let output = card.output;
    let height = ui.state(("output-card-height", output.id), || HEADER_HEIGHT);
    let measured = height.clone();
    let frame = Modifier::new()
        .fill_max_width()
        .material(glass::card(height.get()), Corners::all(ROUNDING))
        .insets(Insets {
            top: CARD_TOP,
            bottom: CARD_BOTTOM,
            ..Insets::default()
        })
        .on_measure(move |size| measured.set_if_changed(size.height));
    let expanded = card.expanded.with(|expanded| expanded.contains(&output.id));
    ui.column(frame, |ui| {
        compose_header(ui, output, expanded, card.expanded, actions);
        compose_apps(ui, card, actions);
        if expanded {
            compose_picker(ui, card, actions);
        }
    });
}

fn compose_header(
    ui: &mut Ui,
    output: &Output,
    expanded: bool,
    every_expanded: &State<BTreeSet<OutputId>>,
    actions: &Actions,
) {
    let toggling = every_expanded.clone();
    let id = output.id;
    let toggle = move || {
        toggling.update(|expanded| {
            if !expanded.remove(&id) {
                expanded.extend([id]);
            }
        });
    };
    let row = Modifier::new()
        .fill_max_width()
        .height(HEADER_HEIGHT)
        .insets(Insets {
            left: HEADER_LEFT,
            right: RIGHT,
            ..Insets::default()
        })
        .accessible_name(output.name.as_deref().unwrap_or(UNKNOWN));
    ui.button(row, toggle, |ui| {
        let line = Modifier::new()
            .fill_max_width()
            .gap(GAP)
            .align_items(Align::Center);
        ui.row(line, |ui| {
            compose_output_icon(ui, output.default);
            let name = Modifier::new()
                .weight(1.0)
                .max_lines(NAME_LINES)
                .font_size(type_size::BODY)
                .color(tint::TEXT);
            ui.text(output.name.as_deref().unwrap_or(UNKNOWN), name);
            if output.default {
                compose_default_badge(ui);
            } else {
                compose_set_default(ui, id, actions);
            }
            let ink = if expanded {
                tint::ACCENT
            } else {
                tint::SECONDARY
            };
            compose_icon(ui, icons::expander(expanded), EXPANDER_ICON, ink);
        });
    });
}

fn compose_output_icon(ui: &mut Ui, default: bool) {
    let (material, ink) = if default {
        (glass::lit(OUTPUT_ICON_DIAMETER), tint::ON_LIT)
    } else {
        (glass::button(OUTPUT_ICON_DIAMETER), tint::TEXT)
    };
    let circle = Modifier::new()
        .material(material, Corners::all(OUTPUT_ICON_DIAMETER / 2.0))
        .padding((OUTPUT_ICON_DIAMETER - OUTPUT_ICON) / 2.0)
        .color(ink);
    let options = IconOptions {
        size: Some(OUTPUT_ICON),
        ..IconOptions::default()
    };
    ui.icon(icons::audio_output(default), options, circle);
}

fn compose_default_badge(ui: &mut Ui) {
    let badge = Modifier::new()
        .height(BADGE_HEIGHT)
        .material(glass::lit(BADGE_HEIGHT), Corners::all(BADGE_HEIGHT / 2.0))
        .padding_xy(Dp::new(6.0), Dp::ZERO)
        .align_items(Align::Center);
    ui.row(badge, |ui| {
        let text = Modifier::new()
            .font_size(BADGE_SIZE)
            .font_weight(FontWeight::SEMI_BOLD)
            .color(tint::ON_LIT);
        ui.text(DEFAULT_BADGE, text);
    });
}

fn compose_set_default(ui: &mut Ui, output: OutputId, actions: &Actions) {
    let choosing = actions.clone();
    let button = Modifier::new()
        .height(SET_DEFAULT_HEIGHT)
        .material(
            glass::button(SET_DEFAULT_HEIGHT),
            Corners::all(SET_DEFAULT_HEIGHT / 2.0),
        )
        .padding_xy(Dp::new(9.0), Dp::ZERO)
        .accessible_name(SET_DEFAULT);
    let press = move || choosing.audio(AudioCommand::SetDefaultOutput(output));
    ui.button(button, press, |ui| {
        let line = Modifier::new().fill_max_height().align_items(Align::Center);
        ui.row(line, |ui| {
            let text = Modifier::new()
                .max_lines(1)
                .font_size(type_size::CAPTION)
                .color(tint::TEXT);
            ui.text(SET_DEFAULT, text);
        });
    });
}

fn compose_apps(ui: &mut Ui, card: &OutputCard<'_>, actions: &Actions) {
    let output = card.output;
    if output.apps.is_empty() {
        compose_note(ui, NO_APPS, APP_LEFT);
        return;
    }
    let back_to = card.default_output.filter(|_| !output.default);
    for app in &output.apps {
        ui.row(app_row(), |ui| {
            compose_app_label(ui, app, tint::SECONDARY);
            if let Some(default_output) = back_to {
                compose_send_back(ui, app.id, default_output, actions);
            }
        });
    }
}

fn compose_send_back(ui: &mut Ui, app: AppId, default_output: OutputId, actions: &Actions) {
    let moving = actions.clone();
    let press = move || {
        moving.audio(AudioCommand::MoveApp {
            app,
            output: default_output,
        });
    };
    let circle = Modifier::new()
        .material(
            glass::button(SEND_BACK_DIAMETER),
            Corners::all(SEND_BACK_DIAMETER / 2.0),
        )
        .padding((SEND_BACK_DIAMETER - SEND_BACK_ICON) / 2.0)
        .accessible_name(SEND_BACK)
        .color(tint::TEXT);
    let options = IconOptions {
        size: Some(SEND_BACK_ICON),
        ..IconOptions::default()
    };
    ui.icon_button(icons::send_back(), options, circle, press);
}

fn compose_picker(ui: &mut Ui, card: &OutputCard<'_>, actions: &Actions) {
    let target = card.output.id;
    let divider = Modifier::new()
        .fill_max_width()
        .padding_xy(DIVIDER_INSET, Dp::ZERO);
    ui.row(divider, |ui| {
        let line = Modifier::new()
            .weight(1.0)
            .height(Dp::new(1.0))
            .material(Material::new(tint::FAINT), Corners::all(Dp::ZERO));
        ui.row(line, |_| {});
    });
    let title = Modifier::new()
        .fill_max_width()
        .height(PICKER_TITLE_HEIGHT)
        .insets(Insets {
            left: PICKER_TITLE_LEFT,
            ..Insets::default()
        })
        .align_items(Align::Center);
    ui.row(title, |ui| {
        let text = Modifier::new()
            .font_size(BADGE_SIZE + Sp::new(1.0))
            .color(tint::SECONDARY);
        ui.text(PICKER_TITLE, text);
    });
    let assignable: Vec<&App> = (card.every_output.iter())
        .filter(|output| output.id != target)
        .flat_map(|output| &output.apps)
        .collect();
    if assignable.is_empty() {
        compose_note(ui, NOTHING_TO_ASSIGN, APP_LEFT);
        return;
    }
    for app in assignable {
        let moving = actions.clone();
        let id = app.id;
        let press = move || {
            moving.audio(AudioCommand::MoveApp {
                app: id,
                output: target,
            });
        };
        let row = app_row().accessible_name(app.name.as_deref().unwrap_or(UNKNOWN));
        ui.button(row, press, |ui| {
            let line = Modifier::new()
                .fill_max_width()
                .gap(GAP)
                .align_items(Align::Center);
            ui.row(line, |ui| compose_app_label(ui, app, tint::ACCENT));
        });
    }
}

fn app_row() -> Modifier {
    Modifier::new()
        .fill_max_width()
        .height(ROW_HEIGHT)
        .insets(Insets {
            left: APP_LEFT,
            right: RIGHT,
            ..Insets::default()
        })
        .gap(GAP)
        .align_items(Align::Center)
}

fn compose_app_label(ui: &mut Ui, app: &App, ink: Color) {
    compose_icon(ui, icons::app_audio(app.muted), APP_ICON, tint::MUTED);
    let name = Modifier::new()
        .weight(1.0)
        .max_lines(1)
        .font_size(type_size::BODY)
        .color(ink);
    ui.text(app.name.as_deref().unwrap_or(UNKNOWN), name);
}

fn compose_icon(ui: &mut Ui, icon: &'static Icon, size: Dp, ink: Color) {
    let options = IconOptions {
        size: Some(size),
        ..IconOptions::default()
    };
    ui.icon(icon, options, Modifier::new().color(ink));
}

fn compose_note(ui: &mut Ui, note: &'static str, left: Dp) {
    let text = Modifier::new()
        .padding_xy(Dp::ZERO, Dp::new(2.0))
        .insets(Insets {
            left,
            ..Insets::default()
        })
        .font_size(type_size::CAPTION)
        .color(tint::MUTED);
    ui.text(note, text);
}
