// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod clock;
mod copy;
mod entry;
mod field;
mod icons;
mod media;
mod notices;

use entry::PasswordEntry;
use hyprland_glass as glass;
use hyprland_shell_data::media::{MediaCommand, NowPlaying};
use jiff::ZonedDateTime;
use lavashell::prelude::*;
use std::rc::Rc;
use zeroize::Zeroizing;

const CLOCK_TO_NOTICES: Dp = Dp::new(80.0);
const NOTICES_TO_FIELD: Dp = Dp::new(58.0);
const FIELD_TO_MEDIA: Dp = Dp::new(22.0);
const COLUMN_WIDTH: Dp = Dp::new(500.0);

#[derive(Clone, PartialEq)]
pub struct NotifyingApp {
    pub name: String,
    pub icon: Option<Image>,
    pub count: usize,
}

#[derive(Clone, PartialEq)]
pub struct ShownMedia {
    pub playing: NowPlaying,
    pub art: Option<Image>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckOutcome {
    Accepted,
    Rejected,
    Uncheckable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CheckState {
    Waiting,
    Checking,
    Finished(CheckOutcome),
}

#[derive(Debug)]
pub struct CheckerGone;

pub struct SceneActions {
    pub check_password: Box<dyn Fn(Zeroizing<String>) -> Result<(), CheckerGone>>,
    pub control_media: Box<dyn Fn(MediaCommand)>,
    pub unlock: Box<dyn Fn()>,
}

#[derive(Clone)]
pub struct UnlockScene {
    pub clock: State<Option<ZonedDateTime>>,
    pub notifying_apps: State<Vec<NotifyingApp>>,
    pub media: State<Option<ShownMedia>>,
    entry: PasswordEntry,
    check: State<CheckState>,
    caps_lock: State<bool>,
    rejections: State<u32>,
    actions: Rc<SceneActions>,
}

impl UnlockScene {
    #[must_use]
    pub fn new(actions: SceneActions) -> Self {
        Self {
            clock: State::new(None),
            notifying_apps: State::new(Vec::new()),
            media: State::new(None),
            entry: PasswordEntry::default(),
            check: State::new(CheckState::Waiting),
            caps_lock: State::new(false),
            rejections: State::new(0),
            actions: Rc::new(actions),
        }
    }

    pub fn take_key(&self, event: &InputEvent) {
        match event {
            InputEvent::CapsLock(engaged) => self.caps_lock.set(*engaged),
            InputEvent::Key {
                key: Key::Enter, ..
            } => self.submit(),
            _ if self.takes_typing() && self.entry.edit(event) => {
                self.check.set(CheckState::Waiting);
            }
            _ => {}
        }
    }

    pub fn report(&self, outcome: CheckOutcome) {
        if outcome != CheckOutcome::Accepted {
            self.entry.clear();
        }
        if outcome == CheckOutcome::Rejected {
            self.rejections
                .update(|count| *count = count.wrapping_add(1));
        }
        self.check.set(CheckState::Finished(outcome));
    }

    fn submit(&self) {
        if !self.takes_typing() {
            return;
        }
        if let Some(password) = self.entry.typed() {
            self.check.set(CheckState::Checking);
            if (self.actions.check_password)(password).is_err() {
                self.report(CheckOutcome::Uncheckable);
            }
        }
    }

    fn takes_typing(&self) -> bool {
        !matches!(
            self.check.peek(),
            CheckState::Checking | CheckState::Finished(CheckOutcome::Accepted)
        )
    }

    fn accepted(&self) -> bool {
        self.check.get() == CheckState::Finished(CheckOutcome::Accepted)
    }
}

pub fn compose_column(ui: &mut Ui, scene: &UnlockScene, backdrop: impl FnOnce(&mut Ui, Modifier)) {
    let fade = unlock_fade(ui, scene);
    let screen = Modifier::new().fill_max_width().fill_max_height();
    ui.stack(screen.clone(), |ui| {
        backdrop(ui, fade.clone());
        let column = screen.align_items(Align::Center).then(fade);
        ui.column(column, |ui| {
            ui.spacer(Dp::ZERO, Dp::ZERO, Modifier::new().weight(1.0));
            clock::compose(ui, &scene.clock);
            if notices::compose(ui, &scene.notifying_apps, CLOCK_TO_NOTICES) {
                ui.spacer(Dp::ZERO, NOTICES_TO_FIELD, Modifier::new());
            } else {
                ui.spacer(Dp::ZERO, CLOCK_TO_NOTICES, Modifier::new());
            }
            field::compose(ui, scene);
            media::compose(ui, scene, FIELD_TO_MEDIA);
            ui.spacer(Dp::ZERO, Dp::ZERO, Modifier::new().weight(1.0));
        });
    });
}

pub fn compose_side(ui: &mut Ui, scene: &UnlockScene, backdrop: impl FnOnce(&mut Ui, Modifier)) {
    let fade = unlock_fade(ui, scene);
    let screen = Modifier::new().fill_max_width().fill_max_height();
    ui.stack(screen, |ui| backdrop(ui, fade));
}

fn unlock_fade(ui: &mut Ui, scene: &UnlockScene) -> Modifier {
    let accepted = scene.accepted();
    let target = if accepted { 0.0 } else { 1.0 };
    match ui.animate("unlock-fade", target, glass::opening_motion()) {
        Ok(fade) => {
            if accepted && fade.is_finished() {
                (scene.actions.unlock)();
            }
            Modifier::new().animated_opacity(fade)
        }
        Err(failure) => {
            log::warn!("the unlock cannot fade: {failure}");
            if accepted {
                (scene.actions.unlock)();
            }
            Modifier::new()
        }
    }
}
