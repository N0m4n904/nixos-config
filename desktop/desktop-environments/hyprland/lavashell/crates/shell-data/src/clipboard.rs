// SPDX-License-Identifier: GPL-3.0-only
mod cliphist;
mod entry_cache;
mod history;
mod listing;

pub use cliphist::{ClipboardError, ClipboardPrograms, RunFailure};
pub use entry_cache::EntryCache;
pub use listing::{ClipboardEntry, EntryContent, EntryId, Picture, PictureFormat};

use history::History;
use lavashell_error_chain::message_chain;
use std::sync::mpsc::{Receiver, RecvError, TryRecvError};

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
    let mut history = History::read(programs, &mut previews);
    report(ClipboardReading::History(
        history.as_ref().map(History::entries),
    ));
    loop {
        let decoding = history
            .as_ref()
            .filter(|read| read.has_flattened_previews());
        let Ok(command) = next_command(commands, decoding.is_some()) else {
            return;
        };
        match (command, &mut history) {
            (Some(command), _) => {
                run(programs, command, &mut report);
                history = History::read(programs, &mut previews);
                report(ClipboardReading::History(
                    history.as_ref().map(History::entries),
                ));
            }
            (None, Some(read)) => {
                read.decode_next_preview(programs, &mut previews);
                if read.has_doubled_its_decoded_previews() {
                    report(ClipboardReading::History(Some(read.entries())));
                }
            }
            (None, None) => {}
        }
    }
}

fn next_command(
    commands: &Receiver<ClipboardCommand>,
    decoding: bool,
) -> Result<Option<ClipboardCommand>, RecvError> {
    if decoding {
        match commands.try_recv() {
            Ok(command) => Ok(Some(command)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(RecvError),
        }
    } else {
        commands.recv().map(Some)
    }
}

fn run(
    programs: &ClipboardPrograms,
    command: ClipboardCommand,
    report: &mut impl FnMut(ClipboardReading),
) {
    match command {
        ClipboardCommand::Copy(entry) => report(ClipboardReading::Copy(copy(programs, entry))),
        ClipboardCommand::Remove(entry) => {
            if let Err(failure) = programs.delete(entry) {
                log::warn!("{}", message_chain(failure));
            }
        }
        ClipboardCommand::Reload => {}
    }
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
