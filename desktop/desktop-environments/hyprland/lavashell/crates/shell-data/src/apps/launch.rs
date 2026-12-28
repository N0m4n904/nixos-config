// SPDX-License-Identifier: GPL-3.0-only
use super::{App, DesktopId};
use std::path::PathBuf;

/// How an app has to be named to the program that starts it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppLaunch {
    ById(DesktopId),
    ByFile(PathBuf),
}

impl App {
    #[must_use]
    pub fn launch(&self) -> AppLaunch {
        if self.id.is_well_formed() {
            AppLaunch::ById(self.id.clone())
        } else {
            AppLaunch::ByFile(self.file.clone())
        }
    }
}
