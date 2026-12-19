// SPDX-License-Identifier: GPL-3.0-only
use super::{INSET, caption};
use hyprland_glass::tint;
use lavashell::prelude::*;

const FACT_GAP: Dp = Dp::new(6.0);
const COLUMN_GAP: Dp = Dp::new(10.0);
const VALUE_SIZE: Sp = Sp::new(12.0);

pub struct Fact {
    pub label: &'static str,
    pub value: String,
    pub ink: Color,
}

pub fn compose_facts(ui: &mut Ui, narrow: &[Fact], wide: &[Fact]) {
    let grid = Modifier::new()
        .fill_max_width()
        .padding_xy(INSET, Dp::new(2.0))
        .gap(FACT_GAP);
    ui.column(grid, |ui| {
        for pair in narrow.chunks(2) {
            ui.row(Modifier::new().fill_max_width().gap(COLUMN_GAP), |ui| {
                for fact in pair {
                    compose_fact(ui, fact);
                }
                if pair.len() == 1 {
                    ui.space(Modifier::new().weight(1.0));
                }
            });
        }
        for fact in wide {
            ui.row(Modifier::new().fill_max_width(), |ui| {
                compose_fact(ui, fact);
            });
        }
    });
}

fn compose_fact(ui: &mut Ui, fact: &Fact) {
    ui.column(Modifier::new().weight(1.0), |ui| {
        ui.text(fact.label, caption(tint::SECONDARY).max_lines(1));
        let value = Modifier::new()
            .max_lines(1)
            .font_size(VALUE_SIZE)
            .color(fact.ink);
        ui.text(fact.value.clone(), value);
    });
}
