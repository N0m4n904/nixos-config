// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
#[cfg(test)]
mod tests;

mod account;
mod clock;
mod copy;
mod entry;
mod field;
mod icons;
mod media;
mod notices;
mod pane;
mod power;
mod writing;

use entry::PasswordEntry;
use hyprland_glass_text::GlassLines;
use hyprland_shell_data::media::{MediaCommand, NowPlaying};
use hyprland_shell_data::power::PowerCommand;
use jiff::ZonedDateTime;
use lavashell::prelude::*;
use std::rc::Rc;
use writing::Writing;
use zeroize::Zeroizing;

const CLOCK_TO_NOTICES: Dp = Dp::new(48.0);
const NOTICES_TO_FIELD: Dp = Dp::new(36.0);
const ACCOUNT_TO_FIELD: Dp = Dp::new(18.0);
const FIELD_TO_MEDIA: Dp = Dp::new(14.0);
const COLUMN_WIDTH: Dp = Dp::new(340.0);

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
    pub leave: Box<dyn Fn()>,
}

// What a running session shows on its lock screen: which apps notified, and what plays.
#[derive(Clone)]
pub struct SessionGlance {
    pub notifying_apps: State<Vec<NotifyingApp>>,
    pub media: State<Option<ShownMedia>>,
    control_media: Rc<dyn Fn(MediaCommand)>,
}

impl SessionGlance {
    #[must_use]
    pub fn new(control_media: impl Fn(MediaCommand) + 'static) -> Self {
        Self {
            notifying_apps: State::new(Vec::new()),
            media: State::new(None),
            control_media: Rc::new(control_media),
        }
    }
}

// Who logs in, and the way to restart or shut down before anyone has.
#[derive(Clone)]
pub struct Login {
    display_name: String,
    control_power: Rc<dyn Fn(PowerCommand)>,
}

impl Login {
    #[must_use]
    pub fn new(display_name: String, control_power: impl Fn(PowerCommand) + 'static) -> Self {
        Self {
            display_name,
            control_power: Rc::new(control_power),
        }
    }
}

#[derive(Clone)]
pub enum Purpose {
    Unlock(SessionGlance),
    LogIn(Login),
}

impl Purpose {
    fn check_password_name(&self) -> &'static str {
        match self {
            Purpose::Unlock(_) => copy::UNLOCK,
            Purpose::LogIn(_) => copy::LOG_IN,
        }
    }
}

#[derive(Clone)]
pub struct UnlockScene {
    pub clock: State<Option<ZonedDateTime>>,
    purpose: Purpose,
    entry: PasswordEntry,
    check: State<CheckState>,
    caps_lock: State<bool>,
    rejections: State<u32>,
    actions: Rc<SceneActions>,
}

impl UnlockScene {
    #[must_use]
    pub fn new(actions: SceneActions, purpose: Purpose) -> Self {
        Self {
            clock: State::new(None),
            purpose,
            entry: PasswordEntry::default(),
            check: State::new(CheckState::Waiting),
            caps_lock: State::new(false),
            rejections: State::new(0),
            actions: Rc::new(actions),
        }
    }

    // Keys go to the password field from whichever surface has keyboard focus; only pointer
    // events are handed on.
    #[must_use]
    pub fn take_keys(&self, event: InputEvent) -> Option<InputEvent> {
        self.take_key(&event);
        is_pointer(&event).then_some(event)
    }

    fn take_key(&self, event: &InputEvent) {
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
        if outcome == CheckOutcome::Accepted {
            (self.actions.leave)();
        }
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
}

pub fn compose_column(
    ui: &mut Ui,
    scene: &UnlockScene,
    lines: &GlassLines,
    wallpaper: Option<&Image>,
) {
    let screen = Modifier::new().fill_max_width().fill_max_height();
    let height = ui.state("column-height", || None);
    let measured = height.clone();
    ui.stack(screen.clone(), |ui| {
        ui.column(screen.align_items(Align::Center), |ui| {
            ui.spacer(Dp::ZERO, Dp::ZERO, Modifier::new().weight(1.0));
            let column = Modifier::new()
                .align_items(Align::Center)
                .on_measure(move |size| measured.set_if_changed(Some(size.height)));
            ui.column(column, |ui| compose_blocks(ui, scene));
            ui.spacer(Dp::ZERO, Dp::ZERO, Modifier::new().weight(1.0));
        });
        if let Some(height) = height.get() {
            let writing = Writing {
                lines,
                wallpaper,
                column_top: (ui.viewport().size.height - height) / 2.0,
            };
            clock::write(ui, &scene.clock, &writing);
            if let Purpose::LogIn(login) = &scene.purpose {
                let account_top = clock::HEIGHT + CLOCK_TO_NOTICES;
                account::write_name(ui, &login.display_name, account_top, &writing);
            }
        }
        if let Purpose::LogIn(login) = &scene.purpose {
            power::compose(ui, login);
        }
    });
}

fn compose_blocks(ui: &mut Ui, scene: &UnlockScene) {
    ui.spacer(Dp::ZERO, clock::HEIGHT, Modifier::new());
    match &scene.purpose {
        Purpose::Unlock(glance) => {
            if notices::compose(ui, &glance.notifying_apps, CLOCK_TO_NOTICES) {
                ui.spacer(Dp::ZERO, NOTICES_TO_FIELD, Modifier::new());
            } else {
                ui.spacer(Dp::ZERO, CLOCK_TO_NOTICES, Modifier::new());
            }
            field::compose(ui, scene);
            media::compose(ui, glance, FIELD_TO_MEDIA);
        }
        Purpose::LogIn(login) => {
            ui.spacer(Dp::ZERO, CLOCK_TO_NOTICES, Modifier::new());
            account::compose(ui, &login.display_name);
            ui.spacer(Dp::ZERO, ACCOUNT_TO_FIELD, Modifier::new());
            field::compose(ui, scene);
        }
    }
}

fn is_pointer(event: &InputEvent) -> bool {
    !matches!(
        event,
        InputEvent::Text(_)
            | InputEvent::Key { .. }
            | InputEvent::KeyRelease(_)
            | InputEvent::Shortcut(_)
    )
}
