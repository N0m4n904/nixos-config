// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod background;
mod menu;
mod monitor_watch;
mod portal;
mod session_bus;
mod wallpaper_keeper;

use background::Pictures;
use hyprland_ipc::{Instance, InstanceError};
use hyprland_wallpaper::{WallpaperFiles, WallpaperUnset};
use lavashell::errors::message_chain;
use lavashell::prelude::*;
use menu::{FileDialog, FileDialogClosed};
use std::io;
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;
use wallpaper_keeper::WallpaperKeeper;

fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    match run_desktop() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            log::error!("{}", message_chain(failure));
            ExitCode::FAILURE
        }
    }
}

fn run_desktop() -> Result<(), DesktopError> {
    let files = WallpaperFiles::from_environment()?;
    let instance = Instance::from_environment()?;
    let mut app = App::new();
    let pictures = Pictures::new();
    let shown = pictures.clone();
    let prepared = app.on_message(move |pictures| shown.show(pictures));
    let (dialog_requests, requested_dialogs) = async_channel::unbounded();
    let dialog = FileDialog::new(dialog_requests);
    let closing = dialog.clone();
    let dialog_closed = app.on_message(move |FileDialogClosed| closing.closed());
    app.layers_per_output(move |output| {
        let menu = menu::DesktopMenu::new(&output);
        vec![
            background::layer(&pictures, output, &menu),
            menu::layer(&menu, &dialog),
        ]
    })?;
    let (keeper_requests, requested) = mpsc::channel();
    let watched = keeper_requests.clone();
    let watching = instance.clone();
    spawn("desktop-wallpaper", move || {
        WallpaperKeeper::new(files, instance, prepared).carry_out(requested);
    })?;
    spawn("desktop-monitors", move || {
        monitor_watch::follow(&watching, &watched);
    })?;
    spawn("desktop-bus", move || {
        session_bus::serve(&keeper_requests, &requested_dialogs, &dialog_closed);
    })?;
    lavashell::run(app)?;
    Ok(())
}

fn spawn(name: &'static str, work: impl FnOnce() + Send + 'static) -> Result<(), DesktopError> {
    (thread::Builder::new().name(name.to_owned()).spawn(work))
        .map(drop)
        .map_err(|source| DesktopError::Thread { name, source })
}

#[derive(Debug, thiserror::Error)]
enum DesktopError {
    #[error(transparent)]
    Wallpaper(#[from] WallpaperUnset),
    #[error(transparent)]
    Hyprland(#[from] InstanceError),
    #[error("the {name} thread cannot start")]
    Thread {
        name: &'static str,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    Setup(#[from] lavashell::SetupError),
    #[error(transparent)]
    Run(#[from] lavashell::RunError),
}
