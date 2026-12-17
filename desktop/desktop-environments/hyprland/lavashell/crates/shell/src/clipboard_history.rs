// SPDX-License-Identifier: GPL-3.0-only
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::{Receiver, SyncSender, TrySendError};

pub struct OpenRequest;

pub fn open_on_request(picker: &Path, requests: &Receiver<OpenRequest>) {
    for OpenRequest in requests {
        match Command::new(picker).status() {
            Ok(status) if !status.success() => {
                log::debug!("the clipboard history closed with {status}");
            }
            Ok(_) => {}
            Err(failure) => log::warn!(
                "the clipboard history {} cannot start: {failure}",
                picker.display()
            ),
        }
    }
}

pub fn request_opening(requests: &SyncSender<OpenRequest>) {
    match requests.try_send(OpenRequest) {
        Ok(()) => {}
        Err(TrySendError::Full(OpenRequest)) => log::debug!("the clipboard history is open"),
        Err(TrySendError::Disconnected(OpenRequest)) => {
            log::error!("the clipboard history can no longer be opened");
        }
    }
}
