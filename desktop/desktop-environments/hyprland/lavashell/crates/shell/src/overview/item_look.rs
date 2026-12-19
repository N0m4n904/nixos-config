// SPDX-License-Identifier: GPL-3.0-only
use hyprland_glass::{self as glass, tint};
use lavashell::prelude::*;

const SELECTION_RING: Dp = Dp::new(2.0);

pub fn item_look(height: Dp, rounding: Dp, selected: bool) -> Modifier {
    let corners = Corners::all(rounding);
    let hover = StateStyles::new(move |state| {
        let appearance = InteractionAppearance::default();
        if state.pointer.is_hovered() {
            appearance.material(glass::card(height), corners)
        } else {
            appearance
        }
    })
    .motion(glass::opening_motion());
    let look = Modifier::new().state_styles(hover);
    if selected {
        look.material(glass::card(height), corners)
            .border(tint::ACCENT, SELECTION_RING, corners)
    } else {
        look
    }
}
