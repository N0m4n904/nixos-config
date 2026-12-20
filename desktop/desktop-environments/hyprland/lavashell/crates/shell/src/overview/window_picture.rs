// SPDX-License-Identifier: GPL-3.0-only
use super::shown::ShownWindow;
use lavashell::prelude::*;

pub const ROUNDING: Dp = Dp::new(10.0);
const FILL: Color = Color::rgba(0x00_00_00, 0x4d);
const EDGE: Color = Color::rgba(0xff_ff_ff, 0x1f);
const EDGE_WIDTH: Dp = Dp::new(1.0);
const PLACEHOLDER_SHARE: f64 = 0.4;

pub fn compose(ui: &mut Ui, window: &ShownWindow, size: Size) {
    let corners = Corners::all(ROUNDING);
    let frame = Modifier::new()
        .size(size.width, size.height)
        .background(FILL)
        .border(EDGE, EDGE_WIDTH, corners)
        .clip(corners)
        .align_items(Align::Center);
    ui.column(frame, |ui| {
        if let Some(picture) = &window.picture {
            let fit = ImageFit::Contain(ImagePlacement::default());
            ui.image(picture.clone(), size, fit, Modifier::new());
        } else {
            ui.space(Modifier::new());
            compose_app_icon(ui, window, size.width.min(size.height) * PLACEHOLDER_SHARE);
            ui.space(Modifier::new());
        }
    });
}

pub fn compose_app_icon(ui: &mut Ui, window: &ShownWindow, side: Dp) {
    match &window.icon {
        Some(icon) => ui.image(
            icon.clone(),
            Size::new(side, side),
            ImageFit::Contain(ImagePlacement::default()),
            Modifier::new(),
        ),
        None => ui.spacer(side, side, Modifier::new()),
    }
}
