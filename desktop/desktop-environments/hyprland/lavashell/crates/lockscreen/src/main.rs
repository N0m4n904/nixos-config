// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
mod notices;
mod password;
mod settings;
mod sources;

use hyprland_unlock_scene::{CheckerGone, Purpose, SceneActions, SessionGlance, UnlockScene};
use hyprland_unlock_screens::UnlockScreens;
use lavashell::errors::message_chain;
use lavashell::prelude::*;
use notices::Notices;
use settings::LockSettings;
use sources::Reading;
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;

fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    match lock_session() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            log::error!("{}", message_chain(failure));
            ExitCode::FAILURE
        }
    }
}

// The lock is requested before anything that can fail is read, and nothing below gives up the
// lock: a missing setting or a broken PAM service only makes the password uncheckable, and if
// this program ends without unlocking, the compositor keeps the session locked.
fn lock_session() -> Result<(), LockError> {
    let lock = SessionLock::new();
    let mut app = App::new();
    let settings = LockSettings::from_environment();
    let (passwords, typed) = mpsc::channel();
    let (media_commands, media_requests) = async_channel::unbounded();
    let unlocking = lock.clone();
    let glance = SessionGlance::new(move |command| {
        if let Err(refusal) = media_commands.try_send(command) {
            log::debug!("a media command was dropped: {refusal}");
        }
    });
    let actions = SceneActions {
        check_password: Box::new(move |password| {
            passwords.send(password).map_err(|_unsent_and_wiped| {
                log::error!("the password checker is gone");
                CheckerGone
            })
        }),
        leave: Box::new(move || unlocking.unlock()),
    };
    let scene = UnlockScene::new(actions, Purpose::Unlock(glance.clone()));
    let (glass_orders, ordered) = mpsc::channel();
    let screens = UnlockScreens::new(
        scene.clone(),
        settings.screens.main_monitor.clone(),
        glass_orders,
    );
    let written = screens.clone();
    let glass = app.on_message(move |line| written.show(line));
    let lock_screens = screens.clone();
    app.session_lock(lock, move |monitor| {
        let screens = lock_screens.clone();
        move |ui: &mut Ui| screens.compose(ui, monitor.get().as_ref())
    })?;
    let reported = scene.clone();
    let mut notices = Notices::default();
    let readings = app.on_message(move |reading| match reading {
        Reading::Checked(outcome) => reported.report(outcome),
        Reading::Clock(now) => reported.clock.set(Some(now)),
        Reading::Media(media) => glance.media.set(media),
        Reading::Arrival(arrival, icon) => {
            let apps = notices.take(arrival.id, arrival.app_name, icon);
            glance.notifying_apps.set(apps);
        }
        Reading::Monitors(reading) => screens.take(reading),
    });
    spawn("lock-password", {
        let readings = readings.clone();
        move || password::check_typed(&settings.checker, &typed, &readings)
    });
    spawn("lock-sources", {
        let readings = readings.clone();
        move || sources::follow(&readings, media_requests)
    });
    spawn("lock-monitors", move || {
        hyprland_unlock_screens::follow(&settings.screens, &readings);
    });
    spawn("lock-glass", move || {
        hyprland_glass_text::write_orders(ordered, |line| {
            if let Err(refusal) = glass.send(line) {
                log::debug!("the lock ended before its text was written: {refusal}");
            }
        });
    });
    let typing = scene.clone();
    lavashell::run(app.input_filter(move |_, event| typing.take_keys(event)))?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
enum LockError {
    #[error(transparent)]
    Setup(#[from] lavashell::SetupError),
    #[error(transparent)]
    Run(#[from] lavashell::RunError),
}

fn spawn(name: &str, work: impl FnOnce() + Send + 'static) {
    if let Err(failure) = thread::Builder::new().name(name.to_owned()).spawn(work) {
        log::error!("the {name} thread cannot start: {failure}");
    }
}
