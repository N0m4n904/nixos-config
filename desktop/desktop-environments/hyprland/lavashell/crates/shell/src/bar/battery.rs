// SPDX-License-Identifier: GPL-3.0-only
use super::{GAP, metric};
use crate::{format, icons, tints};
use hyprland_shell_data::battery::Battery;
use lavashell::prelude::{Dp, Modifier, State, Ui, UiExt};

pub fn compose(ui: &mut Ui, battery: &State<Option<Battery>>) {
    let Some(battery) = battery.get() else {
        return;
    };
    ui.row(Modifier::new().padding_xy(GAP, Dp::ZERO), |ui| {
        let tint = tints::battery(battery);
        metric::compose(
            ui,
            icons::battery(battery),
            format::percent(battery.level),
            tint,
        );
    });
}
