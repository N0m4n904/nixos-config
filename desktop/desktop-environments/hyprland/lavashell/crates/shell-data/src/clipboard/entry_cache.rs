// SPDX-License-Identifier: GPL-3.0-only
use super::{ClipboardEntry, EntryId};
use std::collections::{BTreeMap, BTreeSet};

pub struct EntryCache<T>(BTreeMap<EntryId, T>);

impl<T> Default for EntryCache<T> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<T: Clone> EntryCache<T> {
    #[must_use]
    pub fn get(&self, entry: EntryId) -> Option<&T> {
        self.0.get(&entry)
    }

    pub fn get_or_insert_with(&mut self, entry: EntryId, read: impl FnOnce() -> T) -> T {
        self.0.entry(entry).or_insert_with(read).clone()
    }

    pub fn keep_only(&mut self, listed: &[ClipboardEntry]) {
        let listed: BTreeSet<EntryId> = listed.iter().map(|entry| entry.id).collect();
        self.0.retain(|entry, _| listed.contains(entry));
    }
}
