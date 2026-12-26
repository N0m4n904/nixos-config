// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::{COLUMN_WIDTH, CheckOutcome, CheckState, UnlockScene, copy, icons, pane};
use hyprland_glass::{self as glass, PaneTint, tint};
use lavashell::prelude::*;
use std::time::Duration;

const HEIGHT: Dp = Dp::new(44.0);
const LEADING: Dp = Dp::new(18.0);
const TRAILING: Dp = Dp::new(6.0);
const TEXT_SIZE: Sp = Sp::new(15.0);
const DOT: Dp = Dp::new(9.0);
const DOT_GAP: Dp = Dp::new(8.0);
// As many dots as fit beside the button; a longer password keeps showing this many.
const MOST_DOTS: usize = 14;
const CARET: Size = Size::new(Dp::new(2.0), Dp::new(18.0));
const GO: Dp = Dp::new(32.0);
const GO_ICON: Dp = Dp::new(16.0);
const RIM: Dp = Dp::new(1.5);
const GLOW: Dp = Dp::new(3.0);
const READY_GLOW_TINT: Color = Color::rgba(0x5e_b6_f7, 0x59);
const WRONG_GLOW_TINT: Color = Color::rgba(0xff_8a_80, 0x59);
const CARET_BLINK: Duration = Duration::from_millis(530);
const FIELD_TO_MESSAGE: Dp = Dp::new(10.0);
const MESSAGE_HEIGHT: Dp = Dp::new(32.0);
const MESSAGE_PADDING: Dp = Dp::new(16.0);
const MESSAGE_SIZE: Sp = Sp::new(14.0);
const MESSAGE_ICON: Dp = Dp::new(16.0);
const MESSAGE_GAP: Dp = Dp::new(6.0);
const SPIN_TURN: Duration = Duration::from_millis(900);
const SHAKE: [(u64, f64); 6] = [
    (0, 0.0),
    (72, -11.0),
    (144, 8.0),
    (216, -5.0),
    (288, 3.0),
    (360, 0.0),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rim {
    Ready,
    Rejected,
    Plain,
}

impl Rim {
    fn tints(self) -> Option<(Color, Color)> {
        match self {
            Rim::Ready => Some((tint::ACCENT, READY_GLOW_TINT)),
            Rim::Rejected => Some((tint::ERROR, WRONG_GLOW_TINT)),
            Rim::Plain => None,
        }
    }
}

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

fn rim(check: CheckState, takes_typing: bool) -> Rim {
    match (check, takes_typing) {
        (CheckState::Finished(CheckOutcome::Rejected), _) => Rim::Rejected,
        (_, true) => Rim::Ready,
        (_, false) => Rim::Plain,
    }
}

fn compose_field(ui: &mut Ui, scene: &UnlockScene, check: CheckState) {
    let corners = Corners::all(HEIGHT / 2.0);
    let size = Size::new(COLUMN_WIDTH, HEIGHT);
    let mut well = Modifier::new()
        .size(size.width, size.height)
        .material(glass::pane(size, PaneTint::Clear), corners);
    let takes_typing = scene.takes_typing();
    if let Some((edge, glow)) = rim(check, takes_typing).tints() {
        well = (well.border(edge, RIM, corners)).outline(glow, GLOW, corners, Dp::ZERO);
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
            let dot = Modifier::new()
                .clip(Corners::all(DOT / 2.0))
                .background(tint::TEXT);
            for _ in 0..typed.min(MOST_DOTS) {
                ui.spacer(DOT, DOT, dot.clone());
            }
            if takes_typing {
                compose_caret(ui);
            }
            if typed == 0 {
                let placeholder = Modifier::new()
                    .font_size(TEXT_SIZE)
                    .color(tint::MUTED_ON_PANE);
                ui.text(copy::PASSWORD_PLACEHOLDER, placeholder);
            }
        });
        compose_go(ui, scene, typed > 0, check);
    });
}

fn compose_caret(ui: &mut Ui) {
    let blink = blinking(ui).map_or_else(Modifier::new, |blink| {
        Modifier::new().animated_opacity(blink)
    });
    let caret = blink
        .clip(Corners::all(CARET.width))
        .background(tint::ACCENT);
    ui.spacer(CARET.width, CARET.height, caret);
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
        (glass::button_on_pane(GO), tint::MUTED_ON_PANE)
    };
    let mut button = Modifier::new()
        .material(material, round)
        .padding((GO - GO_ICON) / 2.0)
        .accessible_name(scene.purpose.check_password_name())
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
    let (text, tint, weight) = match message {
        Message::None => return ui.spacer(Dp::ZERO, MESSAGE_HEIGHT, Modifier::new()),
        Message::CapsLock => (copy::CAPS_LOCK_ON, tint::AMBER, FontWeight::NORMAL),
        Message::Rejected => (copy::REJECTED, tint::ERROR_ON_PANE, FontWeight::SEMI_BOLD),
        Message::RejectedWithCapsLock => (
            copy::REJECTED_WITH_CAPS_LOCK,
            tint::ERROR_ON_PANE,
            FontWeight::SEMI_BOLD,
        ),
        Message::Uncheckable => (
            copy::UNCHECKABLE,
            tint::ERROR_ON_PANE,
            FontWeight::SEMI_BOLD,
        ),
    };
    let line = pane::pill(ui, MESSAGE_HEIGHT, PaneTint::Smoky)
        .padding_xy(MESSAGE_PADDING, Dp::ZERO)
        .gap(MESSAGE_GAP)
        .align_items(Align::Center);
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

fn blinking(ui: &mut Ui) -> Option<Animation<f64>> {
    let remembered = ui.state("blink", || None::<Animation<f64>>);
    if let Some(blink) = remembered.peek() {
        return Some(blink);
    }
    let blink = (ui.motion().animation(1.0))
        .inspect_err(|failure| log::warn!("the caret cannot blink: {failure}"))
        .ok()?;
    let fade_out_and_in = Keyframes::new([
        Keyframe::new(Duration::ZERO, 1.0).easing(Easing::Smooth),
        Keyframe::new(CARET_BLINK, 0.0).easing(Easing::Smooth),
        Keyframe::new(CARET_BLINK * 2, 1.0),
    ])
    .inspect_err(|failure| log::warn!("the caret cannot blink: {failure}"))
    .ok()?;
    let forever = Playback {
        repeat: Repeat::Forever,
        ..Playback::default()
    };
    blink.play(fade_out_and_in, forever);
    remembered.set(Some(blink.clone()));
    Some(blink)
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
