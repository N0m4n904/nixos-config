// SPDX-License-Identifier: GPL-3.0-only
use crate::actions::Actions;
use crate::icons;
use crate::window_commands::WindowCommand;
use hyprland_glass::{self as glass, tint};
use hyprland_ipc::WindowAddress;
use lavashell::prelude::*;

const DIAMETER: Dp = Dp::new(28.0);
const ICON: Dp = Dp::new(16.0);
const INSET: Dp = Dp::new(8.0);
const FILL: Color = Color::rgba(0x16_18_20, 0xd9);
const CLOSE: &str = "Close";

pub fn compose_over(
    ui: &mut Ui,
    window: WindowAddress,
    picture: Size,
    shown: bool,
    actions: &Actions,
    compose_picture: impl FnOnce(&mut Ui),
) {
    ui.stack(Modifier::new().size(picture.width, picture.height), |ui| {
        compose_picture(ui);
        if shown {
            let corner = Modifier::new().offset(picture.width - DIAMETER - INSET, INSET);
            compose(ui, window, corner, actions);
        }
    });
}

fn compose(ui: &mut Ui, window: WindowAddress, place: Modifier, actions: &Actions) {
    let looks = StateStyles::new(|state| {
        let material = if state.pointer.is_hovered() {
            glass::hovered_close_button(DIAMETER)
        } else {
            Material::new(FILL)
        };
        InteractionAppearance::default().material(material, Corners::all(DIAMETER / 2.0))
    })
    .motion(glass::opening_motion());
    let control = place
        .padding((DIAMETER - ICON) / 2.0)
        .state_styles(looks)
        .accessible_name(CLOSE)
        .color(tint::TEXT);
    let options = IconOptions {
        size: Some(ICON),
        ..IconOptions::default()
    };
    let closing = actions.clone();
    ui.icon_button(icons::close(), options, control, move || {
        closing.window(WindowCommand::Close(window));
    });
}
