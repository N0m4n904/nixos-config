// SPDX-License-Identifier: GPL-3.0-only
//! The .desktop files a person keeps in the Desktop folder.
#[cfg(test)]
mod tests;

mod folder_watch;

use super::{APPLICATION_TYPE, AppIcon};
use folder_watch::FolderWatch;
pub use folder_watch::FolderWatchFailed;
use freedesktop_desktop_entry::{DecodeError, DesktopEntry};
use std::borrow::Cow;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const EXTENSION: &str = "desktop";
// https://www.freedesktop.org/wiki/Software/xdg-user-dirs/ (checked 2026-12-26): the folder used
// where the person has not configured another one.
const DEFAULT_FOLDER: &str = "Desktop";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub file: PathBuf,
    pub name: String,
    pub icon: Option<AppIcon>,
}

#[must_use]
pub fn desktop_folder() -> Option<PathBuf> {
    dirs::desktop_dir().or_else(|| Some(dirs::home_dir()?.join(DEFAULT_FOLDER)))
}

/// Reports the shortcuts in the folder by name, now and whenever they change.
pub fn follow(folder: &Path, mut report: impl FnMut(&[Shortcut])) -> Result<(), FolderWatchFailed> {
    let mut watch = FolderWatch::start(folder)?;
    let mut reported = None;
    loop {
        watch.follow_folder()?;
        let found = shortcuts_in(folder);
        if reported.as_ref() != Some(&found) {
            report(&found);
            reported = Some(found);
        }
        watch.wait_for_change()?;
    }
}

fn shortcuts_in(folder: &Path) -> Vec<Shortcut> {
    let files = match fs::read_dir(folder) {
        Ok(files) => files,
        Err(failure) => {
            if failure.kind() != io::ErrorKind::NotFound {
                log::warn!("{} cannot be listed: {failure}", folder.display());
            }
            return Vec::new();
        }
    };
    let mut shortcuts: Vec<Shortcut> = files
        .filter_map(|file| {
            file.inspect_err(|failure| log::warn!("a file cannot be listed: {failure}"))
                .ok()
        })
        .map(|file| file.path())
        .filter(|file| file.extension().is_some_and(|found| found == EXTENSION))
        .filter_map(|file| {
            shortcut_of(&file)
                .inspect_err(|failure| {
                    log::debug!("{} is no readable shortcut: {failure}", file.display());
                })
                .ok()
                .flatten()
        })
        .collect();
    shortcuts.sort_by_cached_key(|shortcut| (shortcut.name.to_lowercase(), shortcut.file.clone()));
    shortcuts
}

fn shortcut_of(file: &Path) -> Result<Option<Shortcut>, DecodeError> {
    let entry = DesktopEntry::from_path(file, None::<&[&str]>)?;
    if entry.type_() != Some(APPLICATION_TYPE) || entry.hidden() {
        return Ok(None);
    }
    Ok(entry
        .name::<&str>(&[])
        .map(Cow::into_owned)
        .map(|name| Shortcut {
            file: file.to_owned(),
            name,
            icon: entry.icon().map(AppIcon::new),
        }))
}
