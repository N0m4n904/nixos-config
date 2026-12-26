// SPDX-License-Identifier: GPL-3.0-only
//! The shortcuts of the Desktop folder, shown on the wallpaper of the main monitor.
mod double_press;
mod grid;
mod launcher;
mod sources;

use double_press::DoublePress;
use hyprland_app_tile::{self as app_tile, AppTile, CELL, Ground, INSET};
use hyprland_ipc::MonitorDescription;
pub use launcher::ShortcutLauncher;
use lavashell::prelude::*;
use lavashell_core::platform::DOUBLE_PRESS;
pub use sources::{ShownShortcut, follow};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::Instant;

const LEFT: Dp = Dp::new(24.0);
const TOP: Dp = Dp::new(56.0);

pub struct LaunchRequested(pub PathBuf);

#[derive(Clone)]
pub struct DesktopIcons {
    monitor: MonitorDescription,
    shortcuts: State<Vec<ShownShortcut>>,
    selected: State<Option<PathBuf>>,
    presses: Rc<RefCell<DoublePress>>,
    launches: Sender<LaunchRequested>,
}

impl DesktopIcons {
    pub fn new(monitor: MonitorDescription, launches: Sender<LaunchRequested>) -> Self {
        Self {
            monitor,
            shortcuts: State::new(Vec::new()),
            selected: State::new(None),
            presses: Rc::default(),
            launches,
        }
    }

    pub fn show(&self, shortcuts: Vec<ShownShortcut>) {
        self.shortcuts.set(shortcuts);
    }

    pub fn unselect(&self) {
        self.selected.set_if_changed(None);
    }

    /// Fills columns from the left, each down to `bottom`.
    pub fn compose(
        &self,
        ui: &mut Ui,
        output: &MonitorInfo,
        bottom: Dp,
        on_press: &(impl Fn() + Clone + 'static),
    ) {
        let shown_here =
            (output.description.as_deref()).is_some_and(|shown| self.monitor.matches(shown));
        if !shown_here {
            return;
        }
        let shortcuts = self.shortcuts.get();
        let selected = self.selected.get();
        let place = Modifier::new().insets(Insets {
            left: LEFT,
            top: TOP,
            ..Insets::default()
        });
        ui.row(place, |ui| {
            for column in shortcuts.chunks(grid::rows(bottom - TOP, CELL.height).get()) {
                ui.column(Modifier::new(), |ui| {
                    for shown in column {
                        let file = &shown.shortcut.file;
                        ui.key(file, Modifier::new().padding(INSET), |ui| {
                            let is_selected = selected.as_ref() == Some(file);
                            self.compose_shortcut(ui, shown, is_selected, on_press.clone());
                        });
                    }
                });
            }
        });
    }

    fn compose_shortcut(
        &self,
        ui: &mut Ui,
        shown: &ShownShortcut,
        selected: bool,
        on_press: impl Fn() + 'static,
    ) {
        let tile = AppTile {
            name: &shown.shortcut.name,
            icon: shown.icon.as_ref(),
            selected,
            ground: Ground::Wallpaper {
                icon_silhouette: shown.icon_silhouette.as_ref(),
            },
        };
        let (icons, file) = (self.clone(), shown.shortcut.file.clone());
        let double_press = ui.local(&DOUBLE_PRESS);
        app_tile::compose(ui, &tile, move |_| {
            on_press();
            icons.selected.set_if_changed(Some(file.clone()));
            let opens = (icons.presses.borrow_mut()).completes(&file, Instant::now(), double_press);
            if opens && let Err(refusal) = icons.launches.send(LaunchRequested(file.clone())) {
                log::error!("no shortcut can be opened: {refusal}");
            }
        });
    }
}
