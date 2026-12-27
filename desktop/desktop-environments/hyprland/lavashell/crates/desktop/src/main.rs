// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod background;
mod hyprland_watch;
mod icons;
mod menu;
mod portal;
mod session_bus;
mod settings;
mod visibility;
mod wallpaper_keeper;
mod widgets;

use background::Pictures;
use hyprland_ipc::{Instance, InstanceError};
use icons::{DesktopIcons, ShortcutLauncher};
use lavashell::errors::message_chain;
use lavashell::prelude::*;
use menu::{FileDialog, FileDialogClosed};
use settings::{DesktopSettings, SettingsError};
use std::io;
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;
use visibility::Visibility;
use wallpaper_keeper::WallpaperKeeper;
use widgets::{Widgets, WindowReporter};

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
    let settings = DesktopSettings::from_environment()?;
    let instance = Instance::from_environment()?;
    let mut app = App::new();
    let pictures = Pictures::new();
    let shown = pictures.clone();
    let prepared = app.on_message(move |pictures| shown.show(pictures));
    let (glass_orders, ordered) = mpsc::channel();
    let widgets = Widgets::new(glass_orders);
    let (written, reading) = (widgets.clone(), widgets.clone());
    let glass = app.on_message(move |line| written.show(line));
    let readings = app.on_message(move |arrived| reading.take(arrived));
    let (launches, requested_launches) = mpsc::channel();
    let icons = DesktopIcons::new(settings.icon_monitor, launches);
    let showing = icons.clone();
    let shortcuts = app.on_message(move |found| showing.show(found));
    let (dialog_requests, requested_dialogs) = async_channel::unbounded();
    let dialog = FileDialog::new(dialog_requests);
    let closing = dialog.clone();
    let dialog_closed = app.on_message(move |FileDialogClosed| closing.closed());
    let (visibility_changes, changed_visibility) = mpsc::channel();
    let visibility = Visibility::new(settings.desktop_visibility.read(), visibility_changes);
    app.layers_per_output(move |output| {
        let menu = menu::DesktopMenu::new(&output);
        vec![
            background::layer(&pictures, &widgets, &icons, &visibility, output, &menu),
            menu::layer(&menu, &dialog, &visibility),
        ]
    })?;
    let (keeper_requests, requested) = mpsc::channel();
    let watched = keeper_requests.clone();
    let watching = instance.clone();
    let announcing = instance.clone();
    let shortcut_launcher = ShortcutLauncher {
        instance: instance.clone(),
        command_line: settings.shortcut_launch,
    };
    let windows = WindowReporter::new(instance.clone(), readings.clone());
    let sampled_windows = windows.clone();
    spawn("desktop-wallpaper", move || {
        WallpaperKeeper::new(settings.wallpaper, instance, prepared).carry_out(requested);
    })?;
    spawn("desktop-visibility", move || {
        visibility::save_changes(
            &settings.desktop_visibility,
            &announcing,
            changed_visibility,
        );
    })?;
    spawn("desktop-hyprland", move || {
        hyprland_watch::follow(&watching, &watched, &windows);
    })?;
    spawn("desktop-readings", move || {
        widgets::follow(&readings, &sampled_windows);
    })?;
    spawn("desktop-glass", move || {
        hyprland_glass_text::write_orders(ordered, |line| {
            if let Err(refusal) = glass.send(line) {
                log::debug!("the desktop ended before its text was written: {refusal}");
            }
        });
    })?;
    spawn("desktop-shortcuts", move || icons::follow(&shortcuts))?;
    spawn("desktop-launcher", move || {
        shortcut_launcher.carry_out(requested_launches);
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
    Settings(#[from] SettingsError),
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
