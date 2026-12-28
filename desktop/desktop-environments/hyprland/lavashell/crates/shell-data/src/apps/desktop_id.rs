// SPDX-License-Identifier: GPL-3.0-only
use std::str::FromStr;

const EXTENSION: &str = ".desktop";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DesktopId(String);

#[derive(Debug, thiserror::Error)]
pub enum DesktopIdRefusal {
    #[error("a desktop entry id needs a name")]
    Unnamed,
    #[error("the desktop file name {0:?} does not end in .desktop")]
    NoExtension(String),
}

impl DesktopId {
    pub fn from_file_name(file_name: &str) -> Result<Self, DesktopIdRefusal> {
        file_name
            .strip_suffix(EXTENSION)
            .ok_or_else(|| DesktopIdRefusal::NoExtension(file_name.to_owned()))?
            .parse()
    }

    #[must_use]
    pub fn stem(&self) -> &str {
        &self.0
    }

    /// Whether the id follows the specification, which programs that look an app up by it expect.
    #[must_use]
    pub fn is_well_formed(&self) -> bool {
        !self.0.starts_with(['.', '-']) && self.0.chars().all(names_an_entry)
    }

    #[must_use]
    pub fn file_name(&self) -> String {
        format!("{}{EXTENSION}", self.0)
    }
}

impl FromStr for DesktopId {
    type Err = DesktopIdRefusal;

    fn from_str(stem: &str) -> Result<Self, Self::Err> {
        if stem.is_empty() {
            return Err(DesktopIdRefusal::Unnamed);
        }
        Ok(Self(stem.to_owned()))
    }
}

// https://specifications.freedesktop.org/desktop-entry/latest/file-naming.html (checked 2026-12-18)
fn names_an_entry(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
}
