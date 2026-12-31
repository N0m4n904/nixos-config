// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod actions;
mod bar;
mod dock;
mod format;
mod hyprland_watch;
mod icons;
mod main_monitor;
mod notifications;
mod opening;
mod overview;
mod panels;
mod readings;
mod settings;
mod sources;
mod tints;
mod tray_menu;
mod volume_popup;
mod window_commands;

use actions::{Actions, Senders};
use async_channel::Sender;
use dock::shown::DockSources;
use hyprland_ipc::{Instance, InstanceError, MonitorDescription, RequestError};
use hyprland_shell_data::apps::{self, AppCatalog, DesktopId};
use hyprland_shell_data::audio::AudioCommand;
use hyprland_shell_data::clipboard::{ClipboardCommand, ClipboardPrograms};
use hyprland_shell_data::volume::VolumeCommand;
use hyprland_wallpaper::WallpaperFiles;
use hyprland_watch::{FocusMoved, HyprlandLost, WatchReports};
use lavashell::errors::message_chain;
use lavashell::prelude::*;
use main_monitor::MainMonitor;
use overview::shown::OverviewSources;
use overview::{Overview, OverviewToggled};
use panels::{OpenPanels, Panel};
use readings::Readings;
use settings::{Settings, SettingsError};
use sources::overview::OverviewRequest;
use sources::volume::VolumeInputs;
use sources::window_pictures::{self, WantedPicture};
use sources::{ClipboardCopied, Reading};
use std::convert::Infallible;
use std::io;
use std::process::ExitCode;
use std::sync::mpsc::{self, SyncSender};
use std::thread::{self, Scope};
use volume_popup::VolumePopup;
use window_commands::{WindowCommand, WindowCommands};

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
    let settings = Settings::from_environment()?;
    let instance = Instance::from_environment()?;
    let catalog = AppCatalog::read_installed();
    let pinned = pinned_apps(&catalog, &settings.dock_apps);
    let events = instance.events()?;
    let events_stopper = events.stopper()?;
    let (stop, stopped) = async_channel::bounded::<Infallible>(1);
    let lost = thread::scope(|scope| -> Result<_, ShellError> {
        let mut app = App::new();
        let readings = Readings::new();
        let taken = readings.clone();
        let reported = app.on_message(move |reading| taken.take(reading));
        let open_panels = OpenPanels::new();
        let overview = Overview::new();
        let (closing, toggling) = (open_panels.clone(), overview.clone());
        let focus_moved = app.on_message(move |FocusMoved| closing.close_all());
        let overview_toggled = app.on_message(move |OverviewToggled| toggling.toggle());
        let closing = open_panels.clone();
        let clipboard_copied =
            app.on_message(move |ClipboardCopied| closing.close(Panel::Clipboard));
        let volume_popup = VolumePopup::new();
        let (bus, bus_commands) = sources::bus_channels();
        let (audio, volume) = spawn_volume(scope, &mut app, &reported, &volume_popup)?;
        let (notification_commands, notification_requests) = async_channel::unbounded();
        let (on_bus, on_clipboard, on_notifications, on_hyprland) = (
            reported.clone(),
            reported.clone(),
            reported.clone(),
            reported.clone(),
        );
        let stopped = &stopped;
        let main_monitor = MainMonitor::new(
            &instance,
            &settings.bar_monitor,
            &settings.desktop_visibility,
        );
        spawn(scope, "shell-sources", move || {
            sources::follow_all(main_monitor, &on_bus, bus_commands, stopped);
        })?;
        spawn(scope, "notifications", move || {
            sources::serve_notifications(&on_notifications, notification_requests, stopped);
        })?;
        let programs = &settings.clipboard_programs;
        let clipboard = spawn_clipboard(scope, programs, on_clipboard, clipboard_copied)?;
        let wanted_pictures = spawn_window_pictures(scope, reported.clone())?;
        let overview_requests = spawn_overview(scope, &instance, &settings.wallpaper, reported)?;
        let (watched_changes, volume_keys) = (overview_requests.clone(), volume.clone());
        let dock_sources = DockSources {
            catalog: &catalog,
            pinned: &pinned,
            monitor: main_monitor,
        };
        spawn(scope, "hyprland-watch", move || {
            let reports = WatchReports {
                readings: &on_hyprland,
                focus_moved: &focus_moved,
                overview_toggled: &overview_toggled,
                overview_requests: &watched_changes,
                volume_commands: &volume_keys,
            };
            hyprland_watch::follow(&dock_sources, events, &reports);
        })?;
        let window_commands = WindowCommands {
            instance: &instance,
            command_lines: &settings.command_lines,
        };
        let windows = spawn_window_commands(scope, window_commands)?;
        let actions = Actions::new(Senders {
            bus,
            audio,
            volume,
            clipboard,
            notifications: notification_commands,
            panels: open_panels.clone(),
            overview: overview.clone(),
            overview_requests,
            wanted_pictures,
            windows,
        });
        let lost = readings.hyprland_lost.clone();
        let shown = ShownLayers {
            readings,
            actions,
            open_panels,
            overview,
            volume_popup,
        };
        add_layers(&mut app, settings.bar_monitor.clone(), shown)?;
        let watched = lost.clone();
        let run = lavashell::run(app.exit_when(move || watched.peek_with(Option::is_some)));
        drop(stop);
        events_stopper.stop()?;
        run?;
        Ok(lost.update(Option::take))
    })?;
    lost.map_or(Ok(()), |lost| Err(ShellError::HyprlandLost(lost)))
}

struct ShownLayers {
    readings: Readings,
    actions: Actions,
    open_panels: OpenPanels,
    overview: Overview,
    volume_popup: VolumePopup,
}

fn add_layers(
    app: &mut App,
    monitor: MonitorDescription,
    shown: ShownLayers,
) -> Result<(), lavashell::SetupError> {
    let ShownLayers {
        readings,
        actions,
        open_panels,
        overview,
        volume_popup,
    } = shown;
    app.layers_per_output(move |output| {
        let mut layers = vec![
            notifications::layer(&readings, &actions, &output),
            volume_popup::layer(&volume_popup, &readings, &output),
        ];
        let is_main = output.peek_with(|output| {
            (output.description.as_deref()).is_some_and(|shown| monitor.matches(shown))
        });
        if is_main {
            let panel_grab = panels::focus_grab(&open_panels);
            layers.extend(bar::layers(
                &readings,
                &actions,
                output.clone(),
                &panel_grab,
            ));
            layers.push(panels::layer(&readings, &actions, &open_panels, panel_grab));
            layers.push(overview::search_layer(
                &overview, &readings, &actions, &output,
            ));
            layers.push(dock::layer(&readings, &actions, &overview));
        } else {
            layers.push(overview::windows_layer(
                &overview, &readings, &actions, &output,
            ));
        }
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

fn spawn_volume<'scope>(
    scope: &'scope Scope<'scope, '_>,
    app: &mut App,
    readings: &MessageSender<Reading>,
    popup: &VolumePopup,
) -> Result<(Sender<AudioCommand>, Sender<VolumeCommand>), ShellError> {
    let (audio, audio_commands) = async_channel::unbounded();
    let (volume, commands) = async_channel::unbounded();
    let (output_changed, default_outputs) = async_channel::unbounded();
    let popup = popup.clone();
    let popup_changed = app.on_message(move |change| popup.take(change));
    let on_audio = readings.clone();
    spawn(scope, "shell-audio", move || {
        sources::follow_audio(&on_audio, output_changed, &audio_commands);
    })?;
    let (on_volume, inputs) = (
        readings.clone(),
        VolumeInputs {
            commands,
            default_outputs,
            audio: audio.clone(),
        },
    );
    spawn(scope, "shell-volume", move || {
        sources::volume::follow_volume(inputs, &on_volume, &popup_changed);
    })?;
    Ok((audio, volume))
}

fn spawn_overview<'scope>(
    scope: &'scope Scope<'scope, '_>,
    instance: &'scope Instance,
    wallpaper: &'scope WallpaperFiles,
    readings: MessageSender<Reading>,
) -> Result<mpsc::Sender<OverviewRequest>, ShellError> {
    let (overview_requests, requests) = mpsc::channel();
    let overview_sources = OverviewSources {
        instance,
        wallpaper,
    };
    spawn(scope, "overview", move || {
        sources::overview::follow_overview(&overview_sources, &requests, &readings);
    })?;
    Ok(overview_requests)
}

fn spawn_clipboard<'scope>(
    scope: &'scope Scope<'scope, '_>,
    programs: &'scope ClipboardPrograms,
    readings: MessageSender<Reading>,
    copied: MessageSender<ClipboardCopied>,
) -> Result<mpsc::Sender<ClipboardCommand>, ShellError> {
    let (clipboard, commands) = mpsc::channel();
    spawn(scope, "shell-clipboard", move || {
        sources::follow_clipboard(programs, &commands, &readings, &copied);
    })?;
    Ok(clipboard)
}

fn spawn_window_pictures<'scope>(
    scope: &'scope Scope<'scope, '_>,
    readings: MessageSender<Reading>,
) -> Result<async_channel::Sender<Vec<WantedPicture>>, ShellError> {
    let (wanted_pictures, requests) = async_channel::unbounded();
    spawn(scope, "window-pictures", move || {
        async_io::block_on(window_pictures::follow_wanted(&requests, &readings));
    })?;
    Ok(wanted_pictures)
}

fn spawn_window_commands<'scope>(
    scope: &'scope Scope<'scope, '_>,
    window_commands: WindowCommands<'scope>,
) -> Result<SyncSender<WindowCommand>, ShellError> {
    let (windows, window_requests) = mpsc::sync_channel(0);
    spawn(scope, "window-commands", move || {
        window_commands.carry_out_requested(window_requests);
    })?;
    Ok(windows)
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
