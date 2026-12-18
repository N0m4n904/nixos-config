// SPDX-License-Identifier: GPL-3.0-only
use crate::{SpecialWorkspaceRefusal, Workspace};
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecialWorkspace(String);

impl SpecialWorkspace {
    #[must_use]
    pub fn selector(&self) -> String {
        format!("special:{}", self.0)
    }

    #[must_use]
    pub fn is(&self, workspace: &Workspace) -> bool {
        matches!(workspace, Workspace::Special { name } if *name == self.selector())
    }
}

impl FromStr for SpecialWorkspace {
    type Err = SpecialWorkspaceRefusal;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        if name.is_empty() {
            return Err(SpecialWorkspaceRefusal::Unnamed);
        }
        match name
            .chars()
            .find(|&character| !names_a_workspace(character))
        {
            Some(character) => Err(SpecialWorkspaceRefusal::Character {
                name: name.to_owned(),
                character,
            }),
            None => Ok(Self(name.to_owned())),
        }
    }
}

fn names_a_workspace(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
}

#[cfg(test)]
mod tests;
