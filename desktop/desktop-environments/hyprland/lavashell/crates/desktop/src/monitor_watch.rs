// SPDX-License-Identifier: GPL-3.0-only
use crate::wallpaper_keeper::KeeperRequest;
use hyprland_ipc::{Instance, RequestError, WindowEvent};
use lavashell::errors::message_chain;
use std::sync::mpsc::{SendError, Sender};

#[derive(Debug, thiserror::Error)]
enum WatchStopped {
    #[error("the monitors cannot be followed")]
    Hyprland(#[from] RequestError),
    #[error("the wallpaper keeper is gone")]
    KeeperGone(#[from] SendError<KeeperRequest>),
}

pub fn follow(instance: &Instance, keeper: &Sender<KeeperRequest>) {
    if let Err(stopped) = report_changes(instance, keeper) {
        log::warn!("{}", message_chain(stopped));
    }
}

fn report_changes(instance: &Instance, keeper: &Sender<KeeperRequest>) -> Result<(), WatchStopped> {
    let events = instance.events()?;
    keeper.send(KeeperRequest::FitMonitors)?;
    for event in events {
        if let Ok(WindowEvent::MonitorsChanged) = event? {
            keeper.send(KeeperRequest::FitMonitors)?;
        }
    }
    Ok(())
}
