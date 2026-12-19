// SPDX-License-Identifier: GPL-3.0-only
use super::sized;
use crate::icons;
use crate::panels::page_stack::started_once;
use hyprland_glass::{self as glass, tint, type_size};
use lavashell::prelude::*;
use std::time::Duration;

const BUTTON_HEIGHT: Dp = Dp::new(38.0);
const SCAN_ICON: Dp = Dp::new(13.0);
const SPIN_TURN: Duration = Duration::from_secs(1);
const SCAN_AGAIN: &str = "Scan again";

pub struct Pill<'a> {
    pub label: &'a str,
    pub look: PillLook,
    pub enabled: bool,
}

#[derive(Clone, Copy)]
pub enum PillLook {
    Lit,
    Plain(Color),
}

pub fn compose_pill_button(ui: &mut Ui, pill: &Pill<'_>, press: impl FnMut() + 'static) {
    let (material, ink) = match pill.look {
        PillLook::Lit => (glass::lit(BUTTON_HEIGHT), tint::ON_LIT),
        PillLook::Plain(ink) => (glass::button(BUTTON_HEIGHT), ink),
    };
    let button = Modifier::new()
        .fill_max_width()
        .height(BUTTON_HEIGHT)
        .material(material, Corners::all(BUTTON_HEIGHT / 2.0))
        .accessible_name(pill.label)
        .enabled(pill.enabled);
    ui.button(button, press, |ui| {
        let line = Modifier::new()
            .fill_max_width()
            .fill_max_height()
            .align_items(Align::Center);
        ui.row(line, |ui| {
            ui.space(Modifier::new());
            let text = Modifier::new()
                .font_size(type_size::BODY)
                .font_weight(FontWeight::SEMI_BOLD)
                .color(ink);
            ui.text(pill.label, text);
            ui.space(Modifier::new());
        });
    });
}

pub fn compose_scan_button(ui: &mut Ui, scanning: bool, scan: impl FnMut() + 'static) {
    let icon = Modifier::new().color(tint::SECONDARY);
    if scanning {
        ui.key("scan-spinner", Modifier::new(), |ui| {
            let spin = started_once(ui, Radians::new(0.0), |spin| {
                let turn = Keyframes::new([
                    Keyframe::new(Duration::ZERO, Radians::new(0.0)).easing(Easing::Linear),
                    Keyframe::new(SPIN_TURN, Radians::TAU),
                ])?;
                let forever = Playback {
                    repeat: Repeat::Forever,
                    ..Playback::default()
                };
                spin.play(turn, forever);
                Ok::<(), KeyframesError>(())
            });
            let spinning = match spin {
                Some(spin) => icon.animated_rotation(spin),
                None => icon,
            };
            ui.icon(icons::scan(), sized(SCAN_ICON), spinning);
        });
        return;
    }
    let button = icon.accessible_name(SCAN_AGAIN);
    ui.icon_button(icons::scan(), sized(SCAN_ICON), button, scan);
}
