// SPDX-License-Identifier: GPL-3.0-only
use crate::wallpaper_keeper::KeeperRequest;
use crate::widgets::WindowReporter;
use hyprland_ipc::{Instance, RequestError, WindowEvent};
use lavashell::errors::message_chain;
use std::sync::mpsc::{SendError, Sender};

#[derive(Debug, thiserror::Error)]
enum WatchStopped {
    #[error("the monitors and windows cannot be followed")]
    Hyprland(#[from] RequestError),
    #[error("the wallpaper keeper is gone")]
    KeeperGone(#[from] SendError<KeeperRequest>),
}

pub fn follow(instance: &Instance, keeper: &Sender<KeeperRequest>, windows: &WindowReporter) {
    if let Err(stopped) = report_changes(instance, keeper, windows) {
        log::warn!("{}", message_chain(stopped));
    }
}

fn report_changes(
    instance: &Instance,
    keeper: &Sender<KeeperRequest>,
    windows: &WindowReporter,
) -> Result<(), WatchStopped> {
    let events = instance.events()?;
    keeper.send(KeeperRequest::FitMonitors)?;
    for event in events {
        match event? {
            Ok(WindowEvent::MonitorsChanged) => {
                keeper.send(KeeperRequest::FitMonitors)?;
                windows.report();
            }
            Ok(
                WindowEvent::Opened(_)
                | WindowEvent::Closed(_)
                | WindowEvent::Moved(_)
                | WindowEvent::Placed { .. }
                | WindowEvent::FullscreenChanged
                | WindowEvent::WorkspaceShown,
            ) => windows.report(),
            Ok(_) | Err(_) => {}
        }
    }
    Ok(())
}
