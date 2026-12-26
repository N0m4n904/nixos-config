// SPDX-License-Identifier: GPL-3.0-only
use super::{SECTION_GAP, metric};
use crate::{format, icons, tints};
use hyprland_glass::tint;
use hyprland_shell_data::vitals::{Heat, Vitals};
use lavashell::prelude::{Align, Modifier, State, Ui, UiExt};

pub fn compose(ui: &mut Ui, vitals: &State<Option<Vitals>>) {
    let Some(vitals) = vitals.get() else {
        return;
    };
    let row = Modifier::new().gap(SECTION_GAP).align_items(Align::Center);
    ui.row(row, |ui| {
        if let Some(cpu) = vitals.cpu_temperature {
            let tint = tints::heat(Heat::of_cpu(cpu));
            metric::compose(ui, icons::cpu_temperature(), format::celsius(cpu), tint);
        }
        if let Some(gpu) = vitals.gpu_temperature {
            let tint = tints::heat(Heat::of_gpu(gpu));
            metric::compose(ui, icons::gpu_temperature(), format::celsius(gpu), tint);
        }
        if let Some(memory) = vitals.memory {
            metric::compose(
                ui,
                icons::memory(),
                format::fraction(memory.share()),
                tint::TEXT,
            );
        }
        if let Some(frequency) = vitals.frequency {
            let text = frequency.to_string();
            metric::compose(ui, icons::frequency(), text, tint::TEXT);
        }
        if let Some(downstream) = vitals.downstream {
            metric::compose(
                ui,
                icons::downstream(),
                downstream.readable().to_string(),
                tint::TEXT,
            );
        }
        if let Some(upstream) = vitals.upstream {
            metric::compose(
                ui,
                icons::upstream(),
                upstream.readable().to_string(),
                tint::TEXT,
            );
        }
    });
}
