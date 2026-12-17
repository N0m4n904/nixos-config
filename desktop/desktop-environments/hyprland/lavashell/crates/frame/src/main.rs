// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod framed_windows;
mod hyprland_watch;
mod title_bar;
mod window_closer;

use framed_windows::FramedWindows;
use hyprland_ipc::{Instance, InstanceError, RequestError};
use hyprland_watch::{HyprlandLost, HyprlandReport};
use lavashell::errors::message_chain;
use lavashell::prelude::*;
use std::io;
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread::{self, Scope};
use title_bar::TitleBars;

fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    match draw_title_bars() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::error!("{}", message_chain(error));
            ExitCode::FAILURE
        }
    }
}

fn draw_title_bars() -> Result<(), FrameError> {
    let instance = Instance::from_environment()?;
    let events = instance.events()?;
    let stopper = events.stopper()?;
    let lost = State::new(None);
    let run = thread::scope(|scope| -> Result<_, FrameError> {
        let instance = &instance;
        let mut app = App::new();
        let windows = State::new(FramedWindows::default());
        let reports = app.on_message(apply_report(windows.clone(), lost.clone()));
        spawn(scope, "hyprland-watch", move || {
            hyprland_watch::follow(instance, events, &reports);
        })?;
        let (closes, requests) = mpsc::sync_channel(0);
        spawn(scope, "window-closer", move || {
            window_closer::close_requested(instance, requests);
        })?;
        let Ok(close_icon) = lavashell_lucide::X.icon();
        let bars = TitleBars {
            windows: windows.clone(),
            closes,
            close_icon,
        };
        app.windows_for(
            move || windows.peek_with(FramedWindows::addresses),
            move |&address| bars.window_for(address),
        );
        let watched = lost.clone();
        let run = lavashell::run(app.exit_when(move || watched.peek_with(Option::is_some)));
        stopper.stop()?;
        Ok(run)
    })?;
    match lost.update(Option::take) {
        Some(lost) => Err(FrameError::HyprlandLost(lost)),
        None => Ok(run?),
    }
}

fn apply_report(
    windows: State<FramedWindows>,
    lost: State<Option<HyprlandLost>>,
) -> impl FnMut(HyprlandReport) {
    move |report| match report {
        HyprlandReport::Listed(clients) => windows.set(FramedWindows::listed(clients)),
        HyprlandReport::Retitled { address, title } => {
            windows.update(|framed| framed.retitle(address, title));
        }
        HyprlandReport::Lost(error) => lost.set(Some(error)),
    }
}

fn spawn<'scope>(
    scope: &'scope Scope<'scope, '_>,
    name: &'static str,
    work: impl FnOnce() + Send + 'scope,
) -> Result<(), FrameError> {
    (thread::Builder::new().name(name.to_owned()))
        .spawn_scoped(scope, work)
        .map(drop)
        .map_err(|source| FrameError::Spawn { name, source })
}

#[derive(Debug, thiserror::Error)]
enum FrameError {
    #[error(transparent)]
    Instance(#[from] InstanceError),
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("the thread {name} could not start")]
    Spawn {
        name: &'static str,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    Run(#[from] lavashell::RunError),
    #[error("the title bars stopped, because Hyprland was lost")]
    HyprlandLost(#[source] HyprlandLost),
}
