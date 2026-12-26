// SPDX-License-Identifier: GPL-3.0-only
/// The start of the description of a monitor, enough to tell it from the others.
#[derive(Clone, Debug)]
pub struct MonitorDescription(pub String);

impl MonitorDescription {
    #[must_use]
    pub fn matches(&self, description: &str) -> bool {
        description.starts_with(&self.0)
    }
}
