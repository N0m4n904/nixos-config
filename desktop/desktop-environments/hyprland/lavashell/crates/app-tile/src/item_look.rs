// SPDX-License-Identifier: GPL-3.0-only
use crate::Ground;
use hyprland_glass::{self as glass, tint};
use lavashell::prelude::*;

const SELECTION_RING: Dp = Dp::new(2.0);

pub fn item_look(height: Dp, rounding: Dp, selected: bool, ground: Ground<'_>) -> Modifier {
    let corners = Corners::all(rounding);
    let mark = match ground {
        Ground::Dark => glass::card(height),
        Ground::Wallpaper { .. } => glass::mark_on_wallpaper(height),
    };
    let marked = mark.clone();
    let hover = StateStyles::new(move |state| {
        let appearance = InteractionAppearance::default();
        if state.pointer.is_hovered() {
            appearance.material(mark.clone(), corners)
        } else {
            appearance
        }
    })
    .motion(glass::opening_motion());
    let look = Modifier::new().state_styles(hover);
    if selected {
        look.material(marked, corners)
            .border(tint::ACCENT, SELECTION_RING, corners)
    } else {
        look
    }
}
