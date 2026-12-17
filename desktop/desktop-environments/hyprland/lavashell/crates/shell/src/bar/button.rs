// SPDX-License-Identifier: GPL-3.0-only
use hyprland_glass as glass;
use lavashell::prelude::*;

#[derive(Clone, Copy)]
pub struct ButtonSize {
    pub diameter: Dp,
    pub icon: Dp,
}

pub const STATUS: ButtonSize = ButtonSize {
    diameter: Dp::new(28.0),
    icon: Dp::new(17.0),
};

pub const MEDIA: ButtonSize = ButtonSize {
    diameter: Dp::new(22.0),
    icon: Dp::new(15.0),
};

#[derive(Clone, Copy)]
pub struct BarButton {
    pub icon: &'static Icon,
    pub name: &'static str,
    pub tint: Color,
    pub size: ButtonSize,
}

pub fn compose(ui: &mut Ui, button: BarButton, extra: Modifier, press: impl FnMut() + 'static) {
    let BarButton {
        icon,
        name,
        tint,
        size,
    } = button;
    let control = Modifier::new()
        .padding((size.diameter - size.icon) / 2.0)
        .state_styles(hover_glass(size.diameter))
        .accessible_name(name)
        .color(tint)
        .then(extra);
    let options = IconOptions {
        size: Some(size.icon),
        ..IconOptions::default()
    };
    ui.icon_button(icon, options, control, press);
}

pub fn hover_glass(diameter: Dp) -> StateStyles {
    let round = Corners::all(diameter / 2.0);
    StateStyles::new(move |state| {
        let appearance = InteractionAppearance::default();
        if state.pointer.is_hovered() {
            appearance.material(glass::button(diameter), round)
        } else {
            appearance
        }
    })
    .motion(glass::opening_motion())
}
