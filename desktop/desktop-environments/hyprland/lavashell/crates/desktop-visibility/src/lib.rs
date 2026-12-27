// SPDX-License-Identifier: GPL-3.0-only
//! What the user chose to see on the desktop, kept in a file across restarts.
#![forbid(unsafe_code)]
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use std::env::{self, VarError};
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;

const FILE: &str = "HYPRLAND_DESKTOP_VISIBILITY";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopVisibility {
    pub icons: bool,
    pub widgets: bool,
}

impl Default for DesktopVisibility {
    fn default() -> Self {
        Self {
            icons: true,
            widgets: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct VisibilityFile(PathBuf);

#[derive(Debug, thiserror::Error)]
#[error("{FILE} must be set")]
pub struct VisibilityFileUnset(#[source] VarError);

#[derive(Debug, thiserror::Error)]
#[error("what the desktop shows cannot be saved as {}", file.display())]
pub struct VisibilityUnsaved {
    file: PathBuf,
    #[source]
    source: io::Error,
}

impl VisibilityFile {
    pub fn from_environment() -> Result<Self, VisibilityFileUnset> {
        env::var(FILE)
            .map(|path| Self(path.into()))
            .map_err(VisibilityFileUnset)
    }

    #[must_use]
    pub fn read(&self) -> DesktopVisibility {
        self.load().unwrap_or_else(|failure| {
            if failure.kind() != io::ErrorKind::NotFound {
                log::warn!("{} cannot be read: {failure}", self.0.display());
            }
            DesktopVisibility::default()
        })
    }

    pub fn save(&self, visibility: DesktopVisibility) -> Result<(), VisibilityUnsaved> {
        self.replace(visibility)
            .map_err(|source| VisibilityUnsaved {
                file: self.0.clone(),
                source,
            })
    }

    fn load(&self) -> io::Result<DesktopVisibility> {
        Ok(serde_json::from_slice(&fs::read(&self.0)?)?)
    }

    fn replace(&self, visibility: DesktopVisibility) -> io::Result<()> {
        let unfinished = self.0.with_extension("unfinished");
        let file = File::create(&unfinished)?;
        serde_json::to_writer(&file, &visibility)?;
        file.sync_all()?;
        fs::rename(&unfinished, &self.0)
    }
}
