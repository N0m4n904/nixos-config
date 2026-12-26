// SPDX-License-Identifier: GPL-3.0-only
use crate::background::PicturesByOutput;
use hyprland_ipc::Instance;
use hyprland_wallpaper::{
    ChoiceRefused, MonitorPixels, PreparedWallpapers, Wallpaper, WallpaperFiles,
};
use lavashell::errors::message_chain;
use lavashell::prelude::{Image, MessageSender};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;

pub enum KeeperRequest {
    FitMonitors,
    Choose {
        picture: PathBuf,
        outcome: async_channel::Sender<Result<(), ChoiceRefused>>,
    },
}

pub struct WallpaperKeeper {
    files: WallpaperFiles,
    instance: Instance,
    prepared: PreparedWallpapers<Image>,
    shown: MessageSender<PicturesByOutput>,
}

impl WallpaperKeeper {
    pub fn new(
        files: WallpaperFiles,
        instance: Instance,
        shown: MessageSender<PicturesByOutput>,
    ) -> Self {
        Self {
            prepared: PreparedWallpapers::new(files.clone(), Wallpaper::filling),
            files,
            instance,
            shown,
        }
    }

    pub fn carry_out(mut self, requests: Receiver<KeeperRequest>) {
        for request in requests {
            match request {
                KeeperRequest::FitMonitors => self.fit_monitors(),
                KeeperRequest::Choose { picture, outcome } => {
                    let chosen = self.files.choose(&picture);
                    if chosen.is_ok() {
                        self.prepared.forget();
                        self.fit_monitors();
                        self.announce_change();
                    }
                    if let Err(refusal) = outcome.try_send(chosen) {
                        log::debug!("nobody waits for the chosen wallpaper: {refusal}");
                    }
                }
            }
        }
    }

    fn fit_monitors(&mut self) {
        let monitors = match self.instance.monitors() {
            Ok(monitors) => monitors,
            Err(failure) => {
                log::warn!("the monitors cannot be read: {}", message_chain(failure));
                return;
            }
        };
        let pixels: Vec<_> = monitors.iter().map(MonitorPixels::from).collect();
        if let Some(pictures) = self.prepared.changed(&pixels)
            && let Err(refusal) = self.shown.send(pictures)
        {
            log::debug!("the desktop ended before its wallpaper was ready: {refusal}");
        }
    }

    fn announce_change(&self) {
        if let Err(failure) = self.instance.announce_wallpaper_change() {
            log::warn!(
                "the other programs keep the earlier wallpaper: {}",
                message_chain(failure)
            );
        }
    }
}
