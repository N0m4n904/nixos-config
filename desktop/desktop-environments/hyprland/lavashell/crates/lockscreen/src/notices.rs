// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use hyprland_unlock_scene::NotifyingApp;
use lavashell::prelude::Image;
use std::collections::HashSet;
use std::hash::Hash;

// Only which apps notified while locked and how often is kept; a replacement keeps its id and
// so is not counted twice.
pub struct Notices<Id>(Vec<Noticed<Id>>);

struct Noticed<Id> {
    app_name: String,
    icon: Option<Image>,
    ids: HashSet<Id>,
}

impl<Id> Default for Notices<Id> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<Id: Eq + Hash> Notices<Id> {
    pub fn take(&mut self, id: Id, app_name: String, icon: Option<Image>) -> Vec<NotifyingApp> {
        match self
            .0
            .iter_mut()
            .find(|noticed| noticed.app_name == app_name)
        {
            Some(noticed) => {
                let _new = noticed.ids.insert(id);
                noticed.icon = noticed.icon.take().or(icon);
            }
            None => self.0.push(Noticed {
                app_name,
                icon,
                ids: HashSet::from([id]),
            }),
        }
        self.shown()
    }

    fn shown(&self) -> Vec<NotifyingApp> {
        (self.0.iter())
            .map(|noticed| NotifyingApp {
                name: noticed.app_name.clone(),
                icon: noticed.icon.clone(),
                count: noticed.ids.len(),
            })
            .collect()
    }
}
