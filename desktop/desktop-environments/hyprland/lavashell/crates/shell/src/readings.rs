// SPDX-License-Identifier: GPL-3.0-only
use crate::dock::shown::ShownDock;
use crate::hyprland_watch::HyprlandLost;
use crate::overview::shown::{self, ShownApp, ShownWindow};
use crate::sources::{Reading, ShownClipboardEntry, ShownMedia, ShownNotification, ShownTrayItem};
use hyprland_shell_data::audio::{Output, Volume};
use hyprland_shell_data::battery::Battery;
use hyprland_shell_data::bluetooth::Bluetooth;
use hyprland_shell_data::clipboard::CopyOutcome;
use hyprland_shell_data::network::{JoinAttempt, Network};
use hyprland_shell_data::tray::TrayMenu;
use hyprland_shell_data::vitals::Vitals;
use jiff::ZonedDateTime;
use lavashell::prelude::{Image, State};
use std::collections::HashMap;

#[derive(Clone)]
pub struct Readings {
    pub vitals: State<Option<Vitals>>,
    pub now: State<Option<ZonedDateTime>>,
    pub battery: State<Option<Battery>>,
    pub network: State<Option<Network>>,
    pub network_join: State<Option<JoinAttempt>>,
    pub bluetooth: State<Option<Bluetooth>>,
    pub clipboard: State<Option<Vec<ShownClipboardEntry>>>,
    pub clipboard_copy: State<Option<CopyOutcome>>,
    pub media: State<Option<ShownMedia>>,
    pub volume: State<Option<Volume>>,
    pub audio_outputs: State<Option<Vec<Output>>>,
    pub tray: State<Vec<ShownTrayItem>>,
    pub tray_menu: State<Option<TrayMenu>>,
    pub dock: State<Option<ShownDock>>,
    pub window_maximized: State<bool>,
    pub overview_apps: State<Vec<ShownApp>>,
    pub overview_windows: State<Vec<ShownWindow>>,
    pub overview_backdrops: State<HashMap<String, Image>>,
    pub notifications: State<Vec<ShownNotification>>,
    pub focused_monitor: State<Option<String>>,
    pub hyprland_lost: State<Option<HyprlandLost>>,
}

impl Readings {
    pub fn new() -> Self {
        Self {
            vitals: State::new(None),
            now: State::new(None),
            battery: State::new(None),
            network: State::new(None),
            network_join: State::new(None),
            bluetooth: State::new(None),
            clipboard: State::new(None),
            clipboard_copy: State::new(None),
            media: State::new(None),
            volume: State::new(None),
            audio_outputs: State::new(None),
            tray: State::new(Vec::new()),
            tray_menu: State::new(None),
            dock: State::new(None),
            window_maximized: State::new(false),
            overview_apps: State::new(Vec::new()),
            overview_windows: State::new(Vec::new()),
            overview_backdrops: State::new(HashMap::new()),
            notifications: State::new(Vec::new()),
            focused_monitor: State::new(None),
            hyprland_lost: State::new(None),
        }
    }

    pub fn take(&self, reading: Reading) {
        match reading {
            Reading::Vitals(vitals) => self.vitals.set(Some(vitals)),
            Reading::Clock(now) => self.now.set(Some(now)),
            Reading::Battery(battery) => self.battery.set(battery),
            Reading::Network(network) => self.network.set(network),
            Reading::NetworkJoin(attempt) => self.network_join.set(Some(attempt)),
            Reading::Bluetooth(bluetooth) => self.bluetooth.set(bluetooth),
            Reading::ClipboardHistory(entries) => self.clipboard.set(entries),
            Reading::ClipboardCopy(outcome) => self.clipboard_copy.set(Some(outcome)),
            Reading::Media(media) => self.media.set(media),
            Reading::Volume(volume) => self.volume.set(volume),
            Reading::AudioOutputs(outputs) => self.audio_outputs.set(outputs),
            Reading::Tray(items) => self.tray.set(items),
            Reading::TrayMenu(menu) => self.tray_menu.set(Some(menu)),
            Reading::Dock(dock) => self.dock.set(Some(dock)),
            Reading::WindowMaximized(maximized) => {
                self.window_maximized.set_if_changed(maximized);
            }
            Reading::OverviewApps(apps) => self.overview_apps.set(apps),
            Reading::OverviewBackdrops(backdrops) => self.overview_backdrops.set(backdrops),
            Reading::OverviewWindows(mut windows) => self.overview_windows.update(|earlier| {
                shown::keep_earlier_pictures(&mut windows, earlier);
                *earlier = windows;
            }),
            Reading::WindowPicture { window, picture } => self.overview_windows.update(|windows| {
                if let Some(shown) = windows.iter_mut().find(|shown| shown.address == window) {
                    shown.picture = Some(picture);
                }
            }),
            Reading::Notifications(open) => self.notifications.set(open),
            Reading::FocusedMonitor(name) => self.focused_monitor.set(Some(name)),
            Reading::HyprlandLost(lost) => self.hyprland_lost.set(Some(lost)),
        }
    }
}
