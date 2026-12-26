// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod login;
mod settings;
mod sources;

use hyprland_unlock_scene::{CheckerGone, Login, Purpose, SceneActions, UnlockScene};
use hyprland_unlock_screens::UnlockScreens;
use lavashell::errors::message_chain;
use lavashell::prelude::*;
use settings::{GreeterSettings, SettingUnreadable};
use sources::Reading;
use std::cell::Cell;
use std::io;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;

const NAMESPACE: &str = "hyprland-greeter";

// Ending with success tells the program that started the greeter that greetd has the session to
// start; any failure lets it fall back to another greeter.
fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    match greet() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            log::error!("{}", message_chain(failure));
            ExitCode::FAILURE
        }
    }
}

fn greet() -> Result<(), GreeterError> {
    let settings = GreeterSettings::from_environment()?;
    let mut app = App::new();
    let (passwords, typed) = mpsc::channel();
    let (power_commands, power_requests) = async_channel::unbounded();
    let session_started = Rc::new(Cell::new(false));
    let leaving = session_started.clone();
    let actions = SceneActions {
        check_password: Box::new(move |password| {
            passwords.send(password).map_err(|_unsent_and_wiped| {
                log::error!("the login is gone");
                CheckerGone
            })
        }),
        leave: Box::new(move || leaving.set(true)),
    };
    let login = Login::new(settings.display_name, move |command| {
        if let Err(refusal) = power_commands.try_send(command) {
            log::warn!("{command:?} was dropped: {refusal}");
        }
    });
    let scene = UnlockScene::new(actions, Purpose::LogIn(login));
    let (glass_orders, ordered) = mpsc::channel();
    let screens = UnlockScreens::new(
        scene.clone(),
        settings.screens.main_monitor.clone(),
        glass_orders,
    );
    let written = screens.clone();
    let glass = app.on_message(move |line| written.show(line));
    let shown = screens.clone();
    app.layers_per_output(move |output| {
        let screens = shown.clone();
        let surface = LayerSurface::new(NAMESPACE)
            .level(LayerLevel::Overlay)
            .placement(AxisPlacement::Fill, AxisPlacement::Fill)
            .exclusive_zone(ExclusiveZone::IgnoreOthers)
            .exclusive_keyboard();
        vec![Layer::new(surface, move |ui| {
            screens.compose(ui, Some(&output.get()));
        })]
    })?;
    let reported = scene.clone();
    let readings = app.on_message(move |reading| match reading {
        Reading::Checked(outcome) => reported.report(outcome),
        Reading::Clock(now) => reported.clock.set(Some(now)),
        Reading::Monitors(reading) => screens.take(reading),
    });
    spawn("greeter-login", {
        let readings = readings.clone();
        move || login::log_in_with_typed(&settings.login, &typed, &readings)
    })?;
    spawn("greeter-sources", {
        let readings = readings.clone();
        move || sources::follow(&readings, power_requests)
    })?;
    spawn("greeter-monitors", move || {
        hyprland_unlock_screens::follow(&settings.screens, &readings);
    })?;
    spawn("greeter-glass", move || {
        hyprland_glass_text::write_orders(ordered, |line| {
            if let Err(refusal) = glass.send(line) {
                log::debug!("the greeter ended before its text was written: {refusal}");
            }
        });
    })?;
    let ended = session_started.clone();
    lavashell::run(
        app.input_filter(move |_, event| scene.take_keys(event))
            .exit_when(move || ended.get()),
    )?;
    if session_started.get() {
        Ok(())
    } else {
        Err(GreeterError::EndedWithoutSession)
    }
}

#[derive(Debug, thiserror::Error)]
enum GreeterError {
    #[error(transparent)]
    Settings(#[from] SettingUnreadable),
    #[error(transparent)]
    Setup(#[from] lavashell::SetupError),
    #[error(transparent)]
    Run(#[from] lavashell::RunError),
    #[error("the {name} thread cannot start")]
    ThreadUnstarted {
        name: &'static str,
        #[source]
        cause: io::Error,
    },
    #[error("the greeter ended before a session was started")]
    EndedWithoutSession,
}

fn spawn(name: &'static str, work: impl FnOnce() + Send + 'static) -> Result<(), GreeterError> {
    (thread::Builder::new().name(name.to_owned()))
        .spawn(work)
        .map(drop)
        .map_err(|cause| GreeterError::ThreadUnstarted { name, cause })
}
