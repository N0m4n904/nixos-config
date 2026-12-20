// SPDX-License-Identifier: GPL-3.0-only
use super::listing::{self, ClipboardEntry, EntryId};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Output, Stdio};

const LIST: &str = "list";
const DECODE: &str = "decode";
const DELETE: &str = "delete";
const PREVIEW_WIDTH: &str = "-preview-width";
// The panel shows the first 300 characters of a text entry.
const PREVIEW_CHARACTERS: u16 = 300;
// cliphist reads from a database it only creates when it first stores an entry. Before that,
// it ends with this message instead of listing nothing.
// https://github.com/sentriz/cliphist/blob/v0.7.0/cliphist.go#L398 (checked 2026-12-20)
const NOTHING_STORED_YET: &[u8] = b"opening db: please store something first\n";

pub struct ClipboardPrograms {
    pub cliphist: PathBuf,
    pub wl_copy: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum ClipboardError {
    #[error("cliphist cannot list the clipboard history")]
    List(#[source] RunFailure),
    #[error("cliphist cannot decode clipboard entry {0}")]
    Decode(EntryId, #[source] RunFailure),
    #[error("cliphist cannot delete clipboard entry {0}")]
    Delete(EntryId, #[source] RunFailure),
    #[error("wl-copy cannot put clipboard entry {0} on the clipboard")]
    Copy(EntryId, #[source] RunFailure),
}

#[derive(Debug, thiserror::Error)]
pub enum RunFailure {
    #[error("the program cannot start")]
    Start(#[source] io::Error),
    #[error("the program's input cannot be written")]
    Feed(#[source] io::Error),
    #[error("the program cannot be waited for")]
    Wait(#[source] io::Error),
    #[error("the program ended with {0}")]
    Exit(ExitStatus),
}

impl ClipboardPrograms {
    pub fn list(&self) -> Result<Vec<ClipboardEntry>, ClipboardError> {
        let listing = Command::new(&self.cliphist)
            .args([PREVIEW_WIDTH, &PREVIEW_CHARACTERS.to_string(), LIST])
            .output()
            .map_err(|failure| ClipboardError::List(RunFailure::Start(failure)))?;
        if listing.stderr == NOTHING_STORED_YET {
            return Ok(Vec::new());
        }
        if !listing.stderr.is_empty() {
            log::warn!(
                "cliphist: {}",
                String::from_utf8_lossy(&listing.stderr).trim_end()
            );
        }
        let listed = printed(listing).map_err(ClipboardError::List)?;
        Ok(listing::entries(&listed))
    }

    pub fn decode(&self, entry: EntryId) -> Result<Vec<u8>, ClipboardError> {
        let decoding = Command::new(&self.cliphist)
            .args([DECODE, &entry.to_string()])
            .stderr(Stdio::inherit())
            .output()
            .map_err(RunFailure::Start)
            .and_then(printed);
        decoding.map_err(|failure| ClipboardError::Decode(entry, failure))
    }

    pub fn text_preview(&self, entry: EntryId) -> Result<String, ClipboardError> {
        let text = self.decode(entry)?;
        let shown = String::from_utf8_lossy(&text);
        Ok(shown
            .trim()
            .chars()
            .take(PREVIEW_CHARACTERS.into())
            .collect())
    }

    pub fn copy(&self, entry: EntryId) -> Result<(), ClipboardError> {
        let content = self.decode(entry)?;
        fed(&mut Command::new(&self.wl_copy), &content)
            .map_err(|failure| ClipboardError::Copy(entry, failure))
    }

    pub fn delete(&self, entry: EntryId) -> Result<(), ClipboardError> {
        let line = format!("{entry}\n");
        fed(Command::new(&self.cliphist).arg(DELETE), line.as_bytes())
            .map_err(|failure| ClipboardError::Delete(entry, failure))
    }
}

fn printed(output: Output) -> Result<Vec<u8>, RunFailure> {
    succeeded(output.status)?;
    Ok(output.stdout)
}

fn fed(program: &mut Command, input: &[u8]) -> Result<(), RunFailure> {
    let (reader, mut writer) = io::pipe().map_err(RunFailure::Feed)?;
    let mut running = program.stdin(reader).spawn().map_err(RunFailure::Start)?;
    let written = writer.write_all(input).map_err(RunFailure::Feed);
    drop(writer);
    let status = running.wait().map_err(RunFailure::Wait)?;
    written?;
    succeeded(status)
}

fn succeeded(status: ExitStatus) -> Result<(), RunFailure> {
    if status.success() {
        Ok(())
    } else {
        Err(RunFailure::Exit(status))
    }
}
