// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod actions;
mod bar;
mod clipboard_history;
mod format;
mod icons;
mod panels;
mod readings;
mod settings;
mod sources;
mod tints;
mod tray_menu;

use actions::{Actions, Senders};
use lavashell::errors::message_chain;
use lavashell::prelude::*;
use panels::PanelSocket;
use readings::Readings;
use settings::{Settings, SettingsError};
use sources::BusCommands;
use std::convert::Infallible;
use std::io;
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread::{self, Scope};

fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    match run_shell() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::error!("{}", message_chain(error));
            ExitCode::FAILURE
        }
    }
}

fn run_shell() -> Result<(), ShellError> {
    let Settings {
        bar_monitor,
        clipboard_history,
        panel_socket,
    } = Settings::from_environment()?;
    let (stop, stopped) = async_channel::bounded::<Infallible>(1);
    thread::scope(|scope| {
        let mut app = App::new();
        let readings = Readings::new();
        let taken = readings.clone();
        let reported = app.on_message(move |reading| taken.take(reading));
        let (media, media_commands) = async_channel::unbounded();
        let (tray, tray_commands) = async_channel::unbounded();
        let (audio, audio_commands) = mpsc::channel();
        let (clipboard_requests, opening) = mpsc::sync_channel(0);
        let bus_commands = BusCommands {
            media: media_commands,
            tray: tray_commands,
        };
        let (on_bus, on_audio) = (reported.clone(), reported);
        let stopped = &stopped;
        spawn(scope, "shell-sources", move || {
            sources::follow_all(&on_bus, bus_commands, stopped);
        })?;
        spawn(scope, "shell-volume", move || {
            sources::follow_volume(&on_audio, &audio_commands);
        })?;
        let picker = &clipboard_history;
        spawn(scope, "clipboard-history", move || {
            clipboard_history::open_on_request(picker, &opening);
        })?;
        let actions = Actions::new(Senders {
            media,
            tray,
            audio,
            clipboard_history: clipboard_requests,
            panels: PanelSocket::new(panel_socket),
        });
        bar::add(&mut app, bar_monitor, readings, actions)?;
        let run = lavashell::run(app);
        drop(stop);
        Ok(run?)
    })
}

fn spawn<'scope>(
    scope: &'scope Scope<'scope, '_>,
    name: &'static str,
    work: impl FnOnce() + Send + 'scope,
) -> Result<(), ShellError> {
    (thread::Builder::new().name(name.to_owned()))
        .spawn_scoped(scope, work)
        .map(drop)
        .map_err(|source| ShellError::Spawn { name, source })
}

#[derive(Debug, thiserror::Error)]
enum ShellError {
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error("the thread {name} could not start")]
    Spawn {
        name: &'static str,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    Setup(#[from] lavashell::SetupError),
    #[error(transparent)]
    Run(#[from] lavashell::RunError),
}
