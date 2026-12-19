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
            .stderr(Stdio::inherit())
            .output();
        let listed = printed(listing).map_err(ClipboardError::List)?;
        Ok(listing::entries(&listed))
    }

    pub fn decode(&self, entry: EntryId) -> Result<Vec<u8>, ClipboardError> {
        let decoding = Command::new(&self.cliphist)
            .args([DECODE, &entry.to_string()])
            .stderr(Stdio::inherit())
            .output();
        printed(decoding).map_err(|failure| ClipboardError::Decode(entry, failure))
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

fn printed(run: io::Result<Output>) -> Result<Vec<u8>, RunFailure> {
    let output = run.map_err(RunFailure::Start)?;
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
