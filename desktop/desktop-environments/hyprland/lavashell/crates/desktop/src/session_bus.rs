// SPDX-License-Identifier: GPL-3.0-only
use crate::menu::{FileDialogClosed, FileDialogRequested};
use crate::portal::file_chooser::{self, DialogFailure};
use crate::portal::notification;
use crate::portal::wallpaper_backend::{self, BackgroundRequest, BackgroundResponse};
use crate::wallpaper_keeper::KeeperRequest;
use async_channel::Receiver;
use futures_lite::future;
use hyprland_wallpaper::ChoiceRefused;
use lavashell::errors::message_chain;
use lavashell::prelude::MessageSender;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use zbus::Connection;

pub fn serve(
    keeper: &Sender<KeeperRequest>,
    dialogs: &Receiver<FileDialogRequested>,
    dialog_closed: &MessageSender<FileDialogClosed>,
) {
    async_io::block_on(async {
        let session = match Connection::session().await {
            Ok(session) => session,
            Err(failure) => {
                log::error!("the wallpaper cannot be changed without a session bus: {failure}");
                return;
            }
        };
        let chooser = WallpaperChooser {
            session: &session,
            keeper,
        };
        let dialogs = chooser.follow_dialogs(dialogs, dialog_closed);
        let ((), ()) = future::zip(dialogs, chooser.serve_other_programs()).await;
    });
}

#[derive(Debug, thiserror::Error)]
enum ChoiceFailed {
    #[error(transparent)]
    Refused(#[from] ChoiceRefused),
    #[error("the wallpaper keeper is gone")]
    KeeperGone,
}

struct WallpaperChooser<'a> {
    session: &'a Connection,
    keeper: &'a Sender<KeeperRequest>,
}

impl WallpaperChooser<'_> {
    async fn follow_dialogs(
        &self,
        requests: &Receiver<FileDialogRequested>,
        closed: &MessageSender<FileDialogClosed>,
    ) {
        while let Ok(FileDialogRequested) = requests.recv().await {
            let picked = file_chooser::pick_picture(self.session).await;
            if let Err(refusal) = closed.send(FileDialogClosed) {
                log::debug!("the desktop ended before its file dialog: {refusal}");
            }
            match picked {
                Ok(picture) => self.show(&picture).await,
                Err(DialogFailure::Cancelled) => {}
                Err(failure) => {
                    log::warn!("no picture was picked: {}", message_chain(failure));
                }
            }
        }
    }

    async fn serve_other_programs(&self) {
        let requests = match wallpaper_backend::serve(self.session).await {
            Ok(requests) => requests,
            Err(failure) => {
                log::warn!("other programs cannot set the wallpaper: {failure}");
                return;
            }
        };
        while let Ok(BackgroundRequest { picture, response }) = requests.recv().await {
            let outcome = match self.choose(picture.clone()).await {
                Ok(()) => BackgroundResponse::Set,
                Err(failure) => {
                    self.tell(&picture, failure).await;
                    BackgroundResponse::Failed
                }
            };
            if let Err(refusal) = response.try_send(outcome) {
                log::debug!("nobody waits for the background: {refusal}");
            }
        }
    }

    async fn show(&self, picture: &Path) {
        if let Err(failure) = self.choose(picture.to_owned()).await {
            self.tell(picture, failure).await;
        }
    }

    async fn choose(&self, picture: PathBuf) -> Result<(), ChoiceFailed> {
        let (outcome, decided) = async_channel::bounded(1);
        (self.keeper.send(KeeperRequest::Choose { picture, outcome }))
            .map_err(|_unsent_request| ChoiceFailed::KeeperGone)?;
        (decided.recv().await)
            .map_err(|_closed| ChoiceFailed::KeeperGone)?
            .map_err(ChoiceFailed::Refused)
    }

    async fn tell(&self, picture: &Path, failure: ChoiceFailed) {
        let summary = match &failure {
            ChoiceFailed::Refused(ChoiceRefused::Unreadable(_)) => "This picture can’t be shown",
            ChoiceFailed::Refused(ChoiceRefused::Unsaved { .. }) | ChoiceFailed::KeeperGone => {
                "The wallpaper couldn’t be saved"
            }
        };
        log::warn!("{}", message_chain(failure));
        let name = (picture.file_name()).map_or_else(
            || picture.display().to_string(),
            |name| name.display().to_string(),
        );
        if let Err(failure) = notification::show(self.session, summary, &name).await {
            log::warn!("the failure cannot be shown: {failure}");
        }
    }
}
