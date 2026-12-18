// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod actions;
mod bar;
mod clipboard_history;
mod dock;
mod format;
mod icons;
mod panels;
mod readings;
mod settings;
mod sources;
mod tints;
mod tray_menu;
mod window_commands;

use actions::{Actions, Senders};
use dock::watch::{DockSources, HyprlandLost};
use hyprland_ipc::{Instance, InstanceError, RequestError};
use hyprland_shell_data::apps::{self, AppCatalog, DesktopId};
use lavashell::errors::message_chain;
use lavashell::prelude::*;
use panels::PanelSocket;
use readings::Readings;
use settings::{MonitorDescription, Settings, SettingsError};
use sources::BusCommands;
use std::convert::Infallible;
use std::io;
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread::{self, Scope};
use window_commands::WindowCommands;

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
        dock_apps,
        command_lines,
        minimized_workspace,
    } = Settings::from_environment()?;
    let instance = Instance::from_environment()?;
    let catalog = AppCatalog::read_installed();
    let pinned = pinned_apps(&catalog, &dock_apps);
    let events = instance.events()?;
    let events_stopper = events.stopper()?;
    let (stop, stopped) = async_channel::bounded::<Infallible>(1);
    let lost = thread::scope(|scope| -> Result<_, ShellError> {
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
        let (on_bus, on_audio, on_hyprland) = (reported.clone(), reported.clone(), reported);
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
        let dock_sources = DockSources {
            instance: &instance,
            catalog: &catalog,
            pinned: &pinned,
            minimized: &minimized_workspace,
            monitor: &bar_monitor,
        };
        spawn(scope, "dock-watch", move || {
            dock::watch::follow(&dock_sources, events, &on_hyprland);
        })?;
        let (windows, window_requests) = mpsc::sync_channel(0);
        let window_commands = WindowCommands {
            instance: &instance,
            monitor: &bar_monitor,
            command_lines: &command_lines,
        };
        spawn(scope, "window-commands", move || {
            window_commands.carry_out_requested(window_requests);
        })?;
        let actions = Actions::new(Senders {
            media,
            tray,
            audio,
            clipboard_history: clipboard_requests,
            panels: PanelSocket::new(panel_socket),
            windows,
        });
        let lost = readings.hyprland_lost.clone();
        add_layers(&mut app, bar_monitor.clone(), readings, actions)?;
        let watched = lost.clone();
        let run = lavashell::run(app.exit_when(move || watched.peek_with(Option::is_some)));
        drop(stop);
        events_stopper.stop()?;
        run?;
        Ok(lost.update(Option::take))
    })?;
    lost.map_or(Ok(()), |lost| Err(ShellError::HyprlandLost(lost)))
}

fn add_layers(
    app: &mut App,
    monitor: MonitorDescription,
    readings: Readings,
    actions: Actions,
) -> Result<(), lavashell::SetupError> {
    app.layers_per_output(move |output| {
        if !monitor.shows(&output) {
            return Vec::new();
        }
        let mut layers = bar::layers(&readings, &actions, output);
        layers.push(dock::layer(&readings, &actions));
        layers
    })
}

fn pinned_apps(catalog: &AppCatalog, dock_apps: &[DesktopId]) -> Vec<apps::App> {
    (dock_apps.iter())
        .filter_map(|id| {
            let app = catalog.app(id);
            if app.is_none() {
                log::warn!("no installed app has the desktop file {}", id.file_name());
            }
            app
        })
        .collect()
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
    #[error(transparent)]
    Instance(#[from] InstanceError),
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("the shell stopped, because Hyprland was lost")]
    HyprlandLost(#[source] HyprlandLost),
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
