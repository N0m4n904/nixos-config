// SPDX-License-Identifier: GPL-3.0-only
#![forbid(unsafe_code)]
#[cfg(test)]
mod tests;

mod monitors;
mod notices;
mod password;
mod settings;
mod sources;

use hyprland_unlock_scene::{CheckerGone, SceneActions, UnlockScene, compose_column, compose_side};
use hyprland_wallpaper::draw_backdrop;
use lavashell::errors::message_chain;
use lavashell::prelude::*;
use monitors::LockWallpaper;
use notices::Notices;
use settings::LockSettings;
use sources::Reading;
use std::collections::HashMap;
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
    let scene = UnlockScene::new(SceneActions {
        check_password: Box::new(move |password| {
            passwords.send(password).map_err(|_unsent_and_wiped| {
                log::error!("the password checker is gone");
                CheckerGone
            })
        }),
        control_media: Box::new(move |command| {
            if let Err(refusal) = media_commands.try_send(command) {
                log::debug!("a media command was dropped: {refusal}");
            }
        }),
        unlock: Box::new(move || unlocking.unlock()),
    });
    let views = LockViews::new(scene.clone(), settings.main_monitor.clone());
    let lock_views = views.clone();
    app.session_lock(lock, move |monitor| {
        let views = lock_views.clone();
        move |ui: &mut Ui| views.compose(ui, &monitor)
    })?;
    let reported = scene.clone();
    let mut notices = Notices::default();
    let shown = views.clone();
    let readings = app.on_message(move |reading| match reading {
        Reading::Checked(outcome) => reported.report(outcome),
        Reading::Clock(now) => reported.clock.set(Some(now)),
        Reading::Media(media) => reported.media.set(media),
        Reading::Arrival(arrival, icon) => {
            let apps = notices.take(arrival.id, arrival.app_name, icon);
            reported.notifying_apps.set(apps);
        }
        Reading::Wallpapers(wallpapers) => shown.wallpapers.set(wallpapers),
        Reading::MainMonitorPresent(present) => shown.main_present.set(present),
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
        monitors::follow(
            settings.wallpaper.as_deref(),
            settings.main_monitor.as_ref(),
            &readings,
        );
    });
    let typing = scene.clone();
    lavashell::run(app.input_filter(move |_, event| {
        typing.take_key(&event);
        is_pointer(&event).then_some(event)
    }))?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
enum LockError {
    #[error(transparent)]
    Setup(#[from] lavashell::SetupError),
    #[error(transparent)]
    Run(#[from] lavashell::RunError),
}

fn is_pointer(event: &InputEvent) -> bool {
    !matches!(
        event,
        InputEvent::Text(_)
            | InputEvent::Key { .. }
            | InputEvent::KeyRelease(_)
            | InputEvent::Shortcut(_)
    )
}

fn spawn(name: &str, work: impl FnOnce() + Send + 'static) {
    if let Err(failure) = thread::Builder::new().name(name.to_owned()).spawn(work) {
        log::error!("the {name} thread cannot start: {failure}");
    }
}

#[derive(Clone)]
struct LockViews {
    scene: UnlockScene,
    main_monitor: Option<settings::MonitorDescription>,
    main_present: State<bool>,
    wallpapers: State<HashMap<String, LockWallpaper>>,
}

impl LockViews {
    fn new(scene: UnlockScene, main_monitor: Option<settings::MonitorDescription>) -> Self {
        Self {
            scene,
            main_monitor,
            main_present: State::new(false),
            wallpapers: State::new(HashMap::new()),
        }
    }

    fn compose(&self, ui: &mut Ui, monitor: &State<Option<MonitorInfo>>) {
        let info = monitor.get();
        let wallpaper = (info.as_ref().and_then(|info| info.name.as_ref())).and_then(|name| {
            self.wallpapers
                .with(|wallpapers| wallpapers.get(name).cloned())
        });
        let backdrop = |ui: &mut Ui, fade: Modifier| {
            if let Some(wallpaper) = &wallpaper {
                let size = ui.viewport().size;
                ui.image(
                    wallpaper.sharp.clone(),
                    size,
                    ImageFit::cover(),
                    Modifier::new(),
                );
            }
            draw_backdrop(
                ui,
                wallpaper.as_ref().map(|wallpaper| &wallpaper.backdrop),
                fade,
            );
        };
        let description = info.as_ref().and_then(|info| info.description.as_deref());
        if shows_column(
            self.main_monitor.as_ref(),
            self.main_present.get(),
            description,
        ) {
            compose_column(ui, &self.scene, backdrop);
        } else {
            compose_side(ui, &self.scene, backdrop);
        }
    }
}

// Unlocking must stay possible, so every monitor shows the password field when the main
// monitor is not set or not connected.
fn shows_column(
    main: Option<&settings::MonitorDescription>,
    main_present: bool,
    description: Option<&str>,
) -> bool {
    main.is_none_or(|main| !main_present || description.is_some_and(|shown| main.matches(shown)))
}
