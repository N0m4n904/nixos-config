// SPDX-License-Identifier: GPL-3.0-only
use crate::bar::button::{self, BarButton, ButtonSize};
use crate::icons;
use hyprland_glass::{self as glass, tint};
use lavashell::prelude::*;

const PLACEHOLDER: &str = "Search apps";
const CLEAR: &str = "Clear search";
const FIELD_TAG: &str = "overview-search";
const WIDTH: Dp = Dp::new(520.0);
const HEIGHT: Dp = Dp::new(40.0);
const PADDING: Dp = Dp::new(16.0);
const GAP: Dp = Dp::new(10.0);
const ICON: Dp = Dp::new(18.0);
const TEXT_SIZE: Sp = Sp::new(15.0);
const CLEAR_BUTTON: ButtonSize = ButtonSize {
    diameter: Dp::new(24.0),
    icon: Dp::new(13.0),
};

pub fn compose(ui: &mut Ui, query: &State<String>) {
    let focus = ui.focus_requests();
    let clearing = query.clone();
    let frame = Modifier::new()
        .width(WIDTH)
        .height(HEIGHT)
        .material(glass::field(), Corners::all(HEIGHT / 2.0))
        .padding_xy(PADDING, Dp::ZERO)
        .gap(GAP)
        .align_items(Align::Center)
        .on_key(move |key| {
            let clears = key == Shortcut::key(Key::Escape) && !clearing.peek_with(String::is_empty);
            if clears {
                clearing.set(String::new());
            }
            clears
        });
    ui.row(frame, |ui| {
        let options = IconOptions {
            size: Some(ICON),
            ..IconOptions::default()
        };
        ui.icon(
            icons::search(),
            options,
            Modifier::new().color(tint::SECONDARY),
        );
        let input = Modifier::new()
            .weight(1.0)
            .accessible_name(PLACEHOLDER)
            .font_size(TEXT_SIZE)
            .color(tint::TEXT)
            .tag(FIELD_TAG)
            .on_measure(move |_| focus.focus(FIELD_TAG));
        let options = TextFieldOptions {
            placeholder: PLACEHOLDER.to_owned(),
            hints: TextHints::default(),
        };
        let typed = query.clone();
        ui.text_input(query.get(), options, input, move |text| typed.set(text));
        if !query.with(String::is_empty) {
            compose_clear_button(ui, query);
        }
    });
}

fn compose_clear_button(ui: &mut Ui, query: &State<String>) {
    let clear_button = BarButton {
        icon: icons::close(),
        name: CLEAR,
        tint: tint::TEXT,
        size: CLEAR_BUTTON,
    };
    let round = Corners::all(CLEAR_BUTTON.diameter / 2.0);
    let look = Modifier::new().material(glass::button(CLEAR_BUTTON.diameter), round);
    let clearing = query.clone();
    button::compose(ui, clear_button, look, move || clearing.set(String::new()));
}
