// SPDX-License-Identifier: GPL-3.0-only
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Workspace {
    Normal(NormalWorkspace),
    Special { name: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct NormalWorkspace {
    pub id: i64,
    pub name: String,
}

impl NormalWorkspace {
    #[must_use]
    pub fn selector(&self) -> String {
        self.id.to_string()
    }
}
