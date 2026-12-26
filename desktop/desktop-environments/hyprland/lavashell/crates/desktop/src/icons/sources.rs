// SPDX-License-Identifier: GPL-3.0-only
use hyprland_app_tile::ICON_PIXELS;
use hyprland_pictures::{app_icon, app_icon_silhouette};
use hyprland_shell_data::apps::AppIcon;
use hyprland_shell_data::apps::shortcuts::{self, Shortcut};
use lavashell::errors::message_chain;
use lavashell::prelude::{Image, MessageSender};

#[derive(Clone)]
pub struct ShownShortcut {
    pub shortcut: Shortcut,
    pub icon: Option<Image>,
    pub icon_silhouette: Option<Image>,
}

pub fn follow(shown: &MessageSender<Vec<ShownShortcut>>) {
    let Some(folder) = shortcuts::desktop_folder() else {
        log::warn!("there is no home folder, so no desktop icons are shown");
        return;
    };
    let report = |found: &[Shortcut]| {
        let pictured = found.iter().cloned().map(ShownShortcut::pictured).collect();
        if let Err(refusal) = shown.send(pictured) {
            log::debug!("the desktop ended before its icons: {refusal}");
        }
    };
    if let Err(failure) = shortcuts::follow(&folder, report) {
        log::warn!(
            "the desktop icons no longer follow their folder: {}",
            message_chain(failure)
        );
    }
}

impl ShownShortcut {
    fn pictured(shortcut: Shortcut) -> Self {
        let any_program = AppIcon::of_any_program();
        let pictured = [shortcut.icon.as_ref(), Some(&any_program)]
            .into_iter()
            .flatten()
            .find_map(|icon| Some((icon, app_icon(icon, ICON_PIXELS)?)));
        let icon_silhouette =
            (pictured.as_ref()).and_then(|(icon, _)| app_icon_silhouette(icon, ICON_PIXELS));
        Self {
            icon: pictured.map(|(_, image)| image),
            icon_silhouette,
            shortcut,
        }
    }
}
