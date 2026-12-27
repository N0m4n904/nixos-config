// SPDX-License-Identifier: GPL-3.0-only
use hyprland_desktop_visibility::{DesktopVisibility, VisibilityFile};
use hyprland_ipc::Instance;
use lavashell::errors::message_chain;
use lavashell::prelude::*;
use std::hash::Hash;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

// Product choice: hidden parts of the desktop fade out and in this fast.
const FADE: Duration = Duration::from_millis(280);

#[derive(Clone)]
pub struct Visibility {
    chosen: State<DesktopVisibility>,
    changes: Sender<DesktopVisibility>,
}

impl Visibility {
    pub fn new(saved: DesktopVisibility, changes: Sender<DesktopVisibility>) -> Self {
        Self {
            chosen: State::new(saved),
            changes,
        }
    }

    pub fn get(&self) -> DesktopVisibility {
        self.chosen.get()
    }

    pub fn toggle_icons(&self) {
        let chosen = self.chosen.peek();
        self.choose(DesktopVisibility {
            icons: !chosen.icons,
            ..chosen
        });
    }

    pub fn toggle_widgets(&self) {
        let chosen = self.chosen.peek();
        self.choose(DesktopVisibility {
            widgets: !chosen.widgets,
            ..chosen
        });
    }

    fn choose(&self, chosen: DesktopVisibility) {
        self.chosen.set(chosen);
        if let Err(refusal) = self.changes.send(chosen) {
            log::error!("what the desktop shows cannot be kept: {refusal}");
        }
    }
}

pub fn save_changes(
    file: &VisibilityFile,
    instance: &Instance,
    changes: Receiver<DesktopVisibility>,
) {
    for chosen in changes {
        if let Err(failure) = file.save(chosen) {
            log::error!("{}", message_chain(failure));
            continue;
        }
        if let Err(failure) = instance.announce_desktop_visibility_change() {
            log::warn!(
                "the top bar does not know yet what the desktop shows: {}",
                message_chain(failure)
            );
        }
    }
}

pub fn compose_fading(
    ui: &mut Ui,
    key: impl Hash,
    visible: bool,
    compose_contents: impl FnOnce(&mut Ui),
) {
    if !visible {
        return;
    }
    let fade = Transition {
        bounds: BoundsMotion::Instant,
        ..Transition::new(Tween::new(FADE))
    }
    .enter(Presence::fade())
    .exit(Presence::fade());
    let fading = Modifier::new()
        .fill_max_width()
        .fill_max_height()
        .transition(fade);
    ui.key(key, fading, compose_contents);
}
