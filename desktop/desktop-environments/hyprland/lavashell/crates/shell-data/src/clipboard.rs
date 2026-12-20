// SPDX-License-Identifier: GPL-3.0-only
mod cliphist;
mod entry_cache;
mod listing;

pub use cliphist::{ClipboardError, ClipboardPrograms, RunFailure};
pub use entry_cache::EntryCache;
pub use listing::{ClipboardEntry, EntryContent, EntryId, Picture, PictureFormat};

use lavashell_error_chain::message_chain;
use std::sync::mpsc::Receiver;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipboardCommand {
    Copy(EntryId),
    Remove(EntryId),
    Reload,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClipboardReading {
    History(Option<Vec<ClipboardEntry>>),
    Copy(CopyOutcome),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyOutcome {
    Copied(EntryId),
    Failed(EntryId),
}

pub fn follow(
    programs: &ClipboardPrograms,
    commands: &Receiver<ClipboardCommand>,
    mut report: impl FnMut(ClipboardReading),
) {
    let mut previews = EntryCache::default();
    report(ClipboardReading::History(read_history(
        programs,
        &mut previews,
    )));
    for command in commands {
        match command {
            ClipboardCommand::Copy(entry) => {
                report(ClipboardReading::Copy(copy(programs, entry)));
            }
            ClipboardCommand::Remove(entry) => {
                if let Err(failure) = programs.delete(entry) {
                    log::warn!("{}", message_chain(failure));
                }
            }
            ClipboardCommand::Reload => {}
        }
        report(ClipboardReading::History(read_history(
            programs,
            &mut previews,
        )));
    }
}

fn read_history(
    programs: &ClipboardPrograms,
    previews: &mut EntryCache<String>,
) -> Option<Vec<ClipboardEntry>> {
    let listed = (programs.list())
        .inspect_err(|failure| log::warn!("{}", message_chain(failure)))
        .ok()?;
    previews.keep_only(&listed);
    let with_line_breaks = |ClipboardEntry { id, content }| {
        let content = match content {
            EntryContent::Text(flattened) => {
                EntryContent::Text(previews.get_or_insert_with(id, || {
                    (programs.text_preview(id))
                        .inspect_err(|failure| log::warn!("{}", message_chain(failure)))
                        .unwrap_or(flattened)
                }))
            }
            EntryContent::Picture(picture) => EntryContent::Picture(picture),
        };
        ClipboardEntry { id, content }
    };
    Some(listed.into_iter().map(with_line_breaks).collect())
}

fn copy(programs: &ClipboardPrograms, entry: EntryId) -> CopyOutcome {
    match programs.copy(entry) {
        Ok(()) => CopyOutcome::Copied(entry),
        Err(failure) => {
            log::warn!("{}", message_chain(failure));
            CopyOutcome::Failed(entry)
        }
    }
}
