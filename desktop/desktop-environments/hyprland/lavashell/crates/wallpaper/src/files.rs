// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::{Wallpaper, WallpaperUnreadable};
use lavashell::errors::message_chain;
use std::env::{self, VarError};
use std::fs::{self, File, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const DEFAULT: &str = "HYPRLAND_WALLPAPER_DEFAULT";
const CHOSEN: &str = "HYPRLAND_WALLPAPER_CHOSEN";

// The login screen reads the chosen picture under an account of its own.
const READABLE_BY_EVERY_ACCOUNT: u32 = 0o644;

#[derive(Clone, Debug)]
pub struct WallpaperFiles {
    pub default: PathBuf,
    pub chosen: PathBuf,
}

#[derive(Debug, thiserror::Error)]
#[error("{variable} must be set")]
pub struct WallpaperUnset {
    variable: &'static str,
    #[source]
    source: VarError,
}

#[derive(Debug, thiserror::Error)]
pub enum ChoiceRefused {
    #[error(transparent)]
    Unreadable(#[from] WallpaperUnreadable),
    #[error("the chosen wallpaper cannot be saved as {}", file.display())]
    Unsaved {
        file: PathBuf,
        #[source]
        source: io::Error,
    },
}

impl WallpaperFiles {
    pub fn from_environment() -> Result<Self, WallpaperUnset> {
        Ok(Self {
            default: read_path(DEFAULT)?,
            chosen: read_path(CHOSEN)?,
        })
    }

    pub fn read(&self) -> Result<Wallpaper, WallpaperUnreadable> {
        match Wallpaper::read(&self.chosen) {
            Ok(chosen) => Ok(chosen),
            Err(failure) => {
                if !failure.is_missing_file() {
                    log::warn!("{}", message_chain(failure));
                }
                Wallpaper::read(&self.default)
            }
        }
    }

    pub fn choose(&self, picture: &Path) -> Result<(), ChoiceRefused> {
        drop(Wallpaper::read(picture)?);
        self.save_copy(picture)
            .map_err(|source| ChoiceRefused::Unsaved {
                file: self.chosen.clone(),
                source,
            })
    }

    fn save_copy(&self, picture: &Path) -> io::Result<()> {
        let unfinished = self.chosen.with_extension("unfinished");
        let mut copy = File::create(&unfinished)?;
        let bytes = io::copy(&mut File::open(picture)?, &mut copy)?;
        log::debug!("{bytes} bytes of {} were copied", picture.display());
        copy.set_permissions(Permissions::from_mode(READABLE_BY_EVERY_ACCOUNT))?;
        copy.sync_all()?;
        fs::rename(&unfinished, &self.chosen)
    }
}

fn read_path(variable: &'static str) -> Result<PathBuf, WallpaperUnset> {
    env::var(variable)
        .map(PathBuf::from)
        .map_err(|source| WallpaperUnset { variable, source })
}
