// SPDX-License-Identifier: GPL-3.0-only
mod output_card;

use crate::actions::Actions;
use crate::readings::Readings;
use hyprland_glass::{tint, type_size};
use hyprland_shell_data::audio::OutputId;
use lavashell::prelude::*;
use std::collections::BTreeSet;

const TITLE: &str = "Audio";
const NO_OUTPUTS: &str = "No audio devices";
const TITLE_SIZE: Sp = Sp::new(15.0);
const CARD_GAP: Dp = Dp::new(8.0);
const EMPTY_HEIGHT: Dp = Dp::new(60.0);

pub fn compose(ui: &mut Ui, readings: &Readings, actions: &Actions) {
    let title = Modifier::new()
        .padding_xy(Dp::new(2.0), Dp::ZERO)
        .font_size(TITLE_SIZE)
        .font_weight(FontWeight::SEMI_BOLD)
        .color(tint::TEXT);
    ui.text(TITLE, title);
    let outputs = readings.audio_outputs.get().unwrap_or_default();
    if outputs.is_empty() {
        compose_no_outputs(ui);
        return;
    }
    let expanded = ui.state("expanded-outputs", BTreeSet::<OutputId>::new);
    let default_output = outputs
        .iter()
        .find(|output| output.default)
        .map(|output| output.id);
    ui.column(Modifier::new().fill_max_width().gap(CARD_GAP), |ui| {
        for output in &outputs {
            let card = output_card::OutputCard {
                output,
                every_output: &outputs,
                default_output,
                expanded: &expanded,
            };
            output_card::compose(ui, &card, actions);
        }
    });
}

fn compose_no_outputs(ui: &mut Ui) {
    let area = Modifier::new()
        .fill_max_width()
        .height(EMPTY_HEIGHT)
        .align_items(Align::Center);
    ui.row(area, |ui| {
        ui.space(Modifier::new());
        let text = Modifier::new()
            .font_size(type_size::BODY)
            .color(tint::SECONDARY);
        ui.text(NO_OUTPUTS, text);
        ui.space(Modifier::new());
    });
}
