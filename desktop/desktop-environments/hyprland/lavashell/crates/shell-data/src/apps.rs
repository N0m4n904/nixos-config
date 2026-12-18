// SPDX-License-Identifier: GPL-3.0-only
mod desktop_id;
mod icon;

pub use desktop_id::{DesktopId, DesktopIdRefusal};
use freedesktop_desktop_entry::unicase::Ascii;
use freedesktop_desktop_entry::{DesktopEntry, desktop_entries, find_app_by_id};
pub use icon::{AppIcon, IconFile};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub id: DesktopId,
    pub name: String,
    pub icon: Option<AppIcon>,
}

pub struct AppCatalog {
    entries: Vec<DesktopEntry>,
}

impl AppCatalog {
    #[must_use]
    pub fn read_installed() -> Self {
        Self::from_entries(desktop_entries(&[]))
    }

    fn from_entries(entries: Vec<DesktopEntry>) -> Self {
        let first_by_id: BTreeMap<String, DesktopEntry> = (entries.into_iter().rev())
            .map(|entry| (entry.id().to_owned(), entry))
            .collect();
        Self {
            entries: first_by_id.into_values().collect(),
        }
    }

    #[must_use]
    pub fn app(&self, id: &DesktopId) -> Option<App> {
        (self.entries.iter())
            .find(|entry| entry.id() == id.stem())
            .and_then(app_of)
    }

    #[must_use]
    pub fn app_of_window(&self, class: &str) -> Option<App> {
        find_app_by_id(&self.entries, Ascii::new(class)).and_then(app_of)
    }
}

fn app_of(entry: &DesktopEntry) -> Option<App> {
    let id = (entry.id().parse())
        .inspect_err(|refusal| log::debug!("{refusal}"))
        .ok()?;
    let name = entry.name::<&str>(&[])?.into_owned();
    let icon = entry.icon().map(AppIcon::new);
    Some(App { id, name, icon })
}

#[cfg(test)]
mod tests;
