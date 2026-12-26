// SPDX-License-Identifier: GPL-3.0-only
use hyprland_glass::{self as glass, PaneTint};
use lavashell::prelude::*;

/// The next node composed becomes a pill of glass around its content, as wide as that needs.
pub fn pill(ui: &Ui, height: Dp, tint: PaneTint) -> Modifier {
    shaped(
        ui,
        Corners::all(height / 2.0),
        Size::new(height, height),
        tint,
    )
    .height(height)
}

/// The glass of the next node composed, whose size only its layout knows.
pub fn shaped(ui: &Ui, corners: Corners, at_first: Size, tint: PaneTint) -> Modifier {
    let size = ui.state_of(ui.next_id(), "pane-size", || at_first);
    let material = glass::pane(size.get(), tint);
    Modifier::new()
        .material(material, corners)
        .on_measure(move |measured| size.set_if_changed(measured))
}
