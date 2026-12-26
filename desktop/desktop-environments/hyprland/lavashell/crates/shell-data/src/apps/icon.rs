// SPDX-License-Identifier: GPL-3.0-only
use crate::icon_theme::themed_icon;
use std::path::{Path, PathBuf};

// https://specifications.freedesktop.org/icon-naming-spec/latest/ (checked 2026-12-26)
const ANY_PROGRAM: &str = "application-x-executable";

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AppIcon(String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IconFile {
    Png(PathBuf),
    Svg(PathBuf),
}

impl AppIcon {
    pub(crate) fn new(value: &str) -> Self {
        Self(value.to_owned())
    }

    /// The picture for a program that has none of its own.
    #[must_use]
    pub fn of_any_program() -> Self {
        Self::new(ANY_PROGRAM)
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    #[must_use]
    pub fn file(&self, size_in_pixels: u16) -> Option<IconFile> {
        let path = Path::new(&self.0);
        let found = if path.is_absolute() {
            Some(path.to_owned()).filter(|path| path.is_file())
        } else {
            themed_icon(&self.0, size_in_pixels)
        };
        found.and_then(IconFile::of)
    }
}

impl IconFile {
    pub(super) fn of(path: PathBuf) -> Option<Self> {
        match path.extension()?.to_str()? {
            "png" => Some(Self::Png(path)),
            "svg" => Some(Self::Svg(path)),
            _ => None,
        }
    }
}
