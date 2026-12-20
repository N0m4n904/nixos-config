// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::{CheckOutcome, CheckState, UnlockScene, copy, icons};
use hyprland_glass::{self as glass, tint};
use lavashell::prelude::*;
use std::time::Duration;

const WIDTH: Dp = Dp::new(500.0);
const HEIGHT: Dp = Dp::new(68.0);
const LEADING: Dp = Dp::new(28.0);
const TRAILING: Dp = Dp::new(8.0);
const TEXT_SIZE: Sp = Sp::new(24.0);
const DOT: Dp = Dp::new(14.0);
const DOT_GAP: Dp = Dp::new(12.0);
// As many dots as fit beside the button; a longer password keeps showing this many.
const MOST_DOTS: usize = 14;
const CARET: Size = Size::new(Dp::new(3.0), Dp::new(30.0));
const GO: Dp = Dp::new(52.0);
const GO_ICON: Dp = Dp::new(26.0);
const WRONG_GLOW: Dp = Dp::new(4.0);
const WRONG_GLOW_TINT: Color = Color::rgba(0xff_8a_80, 0x59);
const FIELD_TO_MESSAGE: Dp = Dp::new(16.0);
const MESSAGE_HEIGHT: Dp = Dp::new(34.0);
const MESSAGE_SIZE: Sp = Sp::new(23.0);
const MESSAGE_ICON: Dp = Dp::new(24.0);
const MESSAGE_GAP: Dp = Dp::new(10.0);
const SPIN_TURN: Duration = Duration::from_millis(900);
const SHAKE: [(u64, f64); 6] = [
    (0, 0.0),
    (72, -18.0),
    (144, 14.0),
    (216, -9.0),
    (288, 5.0),
    (360, 0.0),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Message {
    None,
    CapsLock,
    Rejected,
    RejectedWithCapsLock,
    Uncheckable,
}

pub fn compose(ui: &mut Ui, scene: &UnlockScene) {
    let shake = shaken(ui, scene.rejections.get());
    let block = Modifier::new()
        .align_items(Align::Center)
        .gap(FIELD_TO_MESSAGE)
        .then(shake);
    ui.column(block, |ui| {
        let check = scene.check.get();
        compose_field(ui, scene, check);
        compose_message(ui, message(check, scene.caps_lock.get()));
    });
}

fn message(check: CheckState, caps_lock: bool) -> Message {
    match (check, caps_lock) {
        (CheckState::Finished(CheckOutcome::Rejected), true) => Message::RejectedWithCapsLock,
        (CheckState::Finished(CheckOutcome::Rejected), false) => Message::Rejected,
        (CheckState::Finished(CheckOutcome::Uncheckable), _) => Message::Uncheckable,
        (_, true) => Message::CapsLock,
        (_, false) => Message::None,
    }
}

fn compose_field(ui: &mut Ui, scene: &UnlockScene, check: CheckState) {
    let corners = Corners::all(HEIGHT / 2.0);
    let mut well = Modifier::new()
        .size(WIDTH, HEIGHT)
        .material(glass::field(), corners);
    if check == CheckState::Finished(CheckOutcome::Rejected) {
        well = (well.border(tint::ERROR, Dp::new(1.0), corners)).outline(
            WRONG_GLOW_TINT,
            WRONG_GLOW,
            corners,
            Dp::ZERO,
        );
    }
    let well = well
        .insets(Insets {
            left: LEADING,
            right: TRAILING,
            ..Insets::default()
        })
        .gap(DOT_GAP)
        .align_items(Align::Center)
        .accessible_name(copy::PASSWORD_PLACEHOLDER);
    let typed = scene.entry.length();
    ui.row(well, |ui| {
        let typing = Modifier::new()
            .weight(1.0)
            .gap(DOT_GAP)
            .align_items(Align::Center);
        ui.row(typing, |ui| {
            if typed == 0 {
                let placeholder = Modifier::new().font_size(TEXT_SIZE).color(tint::MUTED);
                ui.text(copy::PASSWORD_PLACEHOLDER, placeholder);
                return;
            }
            let dot = Modifier::new()
                .clip(Corners::all(DOT / 2.0))
                .background(tint::TEXT);
            for _ in 0..typed.min(MOST_DOTS) {
                ui.spacer(DOT, DOT, dot.clone());
            }
            if scene.takes_typing() {
                let caret = Modifier::new()
                    .clip(Corners::all(CARET.width))
                    .background(tint::ACCENT);
                ui.spacer(CARET.width, CARET.height, caret);
            }
        });
        compose_go(ui, scene, typed > 0, check);
    });
}

fn compose_go(ui: &mut Ui, scene: &UnlockScene, lit: bool, check: CheckState) {
    let busy = matches!(
        check,
        CheckState::Checking | CheckState::Finished(CheckOutcome::Accepted)
    );
    let round = Corners::all(GO / 2.0);
    let (material, tint) = if lit || busy {
        (glass::lit(GO), tint::ON_LIT)
    } else {
        (glass::button(GO), tint::MUTED)
    };
    let mut button = Modifier::new()
        .material(material, round)
        .padding((GO - GO_ICON) / 2.0)
        .accessible_name(copy::CHECK_PASSWORD)
        .color(tint);
    let options = IconOptions {
        size: Some(GO_ICON),
        ..IconOptions::default()
    };
    if busy {
        if let Some(spin) = spinning(ui) {
            button = button.animated_rotation(spin);
        }
        ui.icon(icons::checking(), options, button);
        return;
    }
    let submitting = scene.clone();
    ui.icon_button(icons::arrow(), options, button, move || submitting.submit());
}

fn compose_message(ui: &mut Ui, message: Message) {
    let line = Modifier::new()
        .height(MESSAGE_HEIGHT)
        .gap(MESSAGE_GAP)
        .align_items(Align::Center);
    let (text, tint, weight) = match message {
        Message::None => return ui.spacer(Dp::ZERO, MESSAGE_HEIGHT, Modifier::new()),
        Message::CapsLock => (copy::CAPS_LOCK_ON, tint::AMBER, FontWeight::NORMAL),
        Message::Rejected => (copy::REJECTED, tint::ERROR, FontWeight::SEMI_BOLD),
        Message::RejectedWithCapsLock => (
            copy::REJECTED_WITH_CAPS_LOCK,
            tint::ERROR,
            FontWeight::SEMI_BOLD,
        ),
        Message::Uncheckable => (copy::UNCHECKABLE, tint::ERROR, FontWeight::SEMI_BOLD),
    };
    ui.row(line, |ui| {
        if message == Message::CapsLock {
            let options = IconOptions {
                size: Some(MESSAGE_ICON),
                ..IconOptions::default()
            };
            ui.icon(icons::caps_lock(), options, Modifier::new().color(tint));
        }
        let words = Modifier::new()
            .font_size(MESSAGE_SIZE)
            .font_weight(weight)
            .color(tint);
        ui.text(text, words);
    });
}

fn shaken(ui: &mut Ui, rejections: u32) -> Modifier {
    let shown = ui.state("shown-rejections", || rejections);
    let offset = ui.state("shake", || None::<Animation<Point>>);
    let animation = match offset.peek() {
        Some(animation) => animation,
        None => match ui.motion().animation(Point::new(Dp::ZERO, Dp::ZERO)) {
            Ok(animation) => {
                offset.set(Some(animation.clone()));
                animation
            }
            Err(failure) => {
                log::warn!("the password field cannot shake: {failure}");
                return Modifier::new();
            }
        },
    };
    if shown.peek() != rejections {
        shown.set(rejections);
        let frames = SHAKE.map(|(at, x)| {
            Keyframe::new(Duration::from_millis(at), Point::new(Dp::new(x), Dp::ZERO))
                .easing(Easing::Smooth)
        });
        match Keyframes::new(frames) {
            Ok(frames) => animation.play(frames, Playback::default()),
            Err(failure) => log::warn!("the password field cannot shake: {failure}"),
        }
    }
    Modifier::new().animated_offset(animation)
}

fn spinning(ui: &mut Ui) -> Option<Animation<Radians>> {
    let remembered = ui.state("spin", || None::<Animation<Radians>>);
    if let Some(spin) = remembered.peek() {
        return Some(spin);
    }
    let spin = (ui.motion().animation(Radians::new(0.0)))
        .inspect_err(|failure| log::warn!("the check cannot spin: {failure}"))
        .ok()?;
    let turn = Keyframes::new([
        Keyframe::new(Duration::ZERO, Radians::new(0.0)).easing(Easing::Linear),
        Keyframe::new(SPIN_TURN, Radians::TAU),
    ])
    .inspect_err(|failure| log::warn!("the check cannot spin: {failure}"))
    .ok()?;
    let forever = Playback {
        repeat: Repeat::Forever,
        ..Playback::default()
    };
    spin.play(turn, forever);
    remembered.set(Some(spin.clone()));
    Some(spin)
}
