// SPDX-License-Identifier: GPL-3.0-only
use super::{ClipboardEntry, ClipboardPrograms, EntryCache, EntryContent};
use lavashell_error_chain::message_chain;
use std::collections::VecDeque;

pub(super) struct History {
    entries: Vec<ClipboardEntry>,
    flattened: VecDeque<usize>,
    decoded: usize,
}

impl History {
    pub fn read(programs: &ClipboardPrograms, previews: &mut EntryCache<String>) -> Option<Self> {
        let mut entries = (programs.list())
            .inspect_err(|failure| log::warn!("{}", message_chain(failure)))
            .ok()?;
        previews.keep_only(&entries);
        let mut flattened = VecDeque::new();
        for (index, entry) in entries.iter_mut().enumerate() {
            if let EntryContent::Text(preview) = &mut entry.content {
                match previews.get(entry.id) {
                    Some(full) => preview.clone_from(full),
                    None => flattened.push_back(index),
                }
            }
        }
        Some(Self {
            entries,
            flattened,
            decoded: 0,
        })
    }

    pub fn entries(&self) -> Vec<ClipboardEntry> {
        self.entries.clone()
    }

    pub fn has_flattened_previews(&self) -> bool {
        !self.flattened.is_empty()
    }

    pub fn decode_next_preview(
        &mut self,
        programs: &ClipboardPrograms,
        previews: &mut EntryCache<String>,
    ) {
        let Some(entry) =
            (self.flattened.pop_front()).and_then(|index| self.entries.get_mut(index))
        else {
            return;
        };
        if let EntryContent::Text(preview) = &mut entry.content {
            *preview = previews.get_or_insert_with(entry.id, || {
                (programs.text_preview(entry.id))
                    .inspect_err(|failure| log::warn!("{}", message_chain(failure)))
                    .unwrap_or_else(|_| preview.clone())
            });
        }
        self.decoded += 1;
    }

    pub fn has_doubled_its_decoded_previews(&self) -> bool {
        self.decoded.is_power_of_two() || self.flattened.is_empty()
    }
}
