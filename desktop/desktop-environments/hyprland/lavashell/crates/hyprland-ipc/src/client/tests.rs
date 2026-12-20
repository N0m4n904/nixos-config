// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use crate::{LayoutPosition, MonitorId, NormalWorkspace, WindowAddressRefusal};

#[derive(Debug, thiserror::Error)]
enum ClientTestFailure {
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error(transparent)]
    Address(#[from] WindowAddressRefusal),
}

const TWO_WINDOWS: &str = r#"[{
    "address": "0x5d9cc9cf1200",
    "mapped": true,
    "workspace": { "address": "2", "id": 2, "type": "normal", "name": "2" },
    "class": "org.gnome.Terminal",
    "monitor": 1,
    "at": [2000, 120],
    "size": [1280, 720],
    "title": "noah@triceratops: ~/Documents",
    "pid": 4211,
    "fullscreen": 0,
    "focusHistoryID": 0
},{
    "address": "0x5d9cc9e04a80",
    "mapped": true,
    "workspace": { "address": "special:minimized", "type": "special", "name": "special:minimized" },
    "class": "zen",
    "monitor": 0,
    "at": [-1920, 0],
    "size": [3440, 1440],
    "title": "Hyprland Wiki — Zen Browser",
    "pid": 4380,
    "fullscreen": 2,
    "focusHistoryID": 1
}]"#;

#[test]
fn the_window_list_keeps_place_size_fullscreen_and_focus_order_of_every_window()
-> Result<(), ClientTestFailure> {
    assert_eq!(
        Client::list_from_json(TWO_WINDOWS)?,
        [
            Client {
                address: "0x5d9cc9cf1200".parse()?,
                class: "org.gnome.Terminal".to_owned(),
                title: "noah@triceratops: ~/Documents".to_owned(),
                workspace: Workspace::Normal(NormalWorkspace {
                    id: 2,
                    name: "2".to_owned(),
                }),
                monitor: MonitorId(1),
                at: LayoutPosition { x: 2000, y: 120 },
                size: WindowSize {
                    width: 1280,
                    height: 720,
                },
                fullscreen: Fullscreen::Off,
                focus_history: 0,
            },
            Client {
                address: "0x5d9cc9e04a80".parse()?,
                class: "zen".to_owned(),
                title: "Hyprland Wiki — Zen Browser".to_owned(),
                workspace: Workspace::Special {
                    name: "special:minimized".to_owned(),
                },
                monitor: MonitorId(0),
                at: LayoutPosition { x: -1920, y: 0 },
                size: WindowSize {
                    width: 3440,
                    height: 1440,
                },
                fullscreen: Fullscreen::On,
                focus_history: 1,
            },
        ]
    );
    Ok(())
}

#[test]
fn only_the_window_first_in_the_focus_history_is_focused() -> Result<(), RequestError> {
    let focused: Vec<bool> = Client::list_from_json(TWO_WINDOWS)?
        .iter()
        .map(Client::is_focused)
        .collect();
    assert_eq!(focused, [true, false]);
    Ok(())
}

#[test]
fn every_fullscreen_mode_but_none_counts_as_fullscreen() {
    let modes: Vec<Fullscreen> = (0..=3).map(Fullscreen::from).collect();
    assert_eq!(
        modes,
        [
            Fullscreen::Off,
            Fullscreen::On,
            Fullscreen::On,
            Fullscreen::On
        ]
    );
}

#[test]
fn an_empty_session_lists_no_window() -> Result<(), RequestError> {
    assert_eq!(Client::list_from_json("[]")?, []);
    Ok(())
}

#[test]
fn a_window_without_a_valid_address_makes_the_list_unreadable() {
    let broken = r#"[{
        "address": "5d9cc9cf1200",
        "workspace": { "type": "normal", "id": 1, "name": "1" },
        "class": "zen",
    "size": [3440, 1440],
        "title": "Zen",
        "fullscreen": 0,
        "focusHistoryID": 0
    }]"#;
    assert!(matches!(
        Client::list_from_json(broken),
        Err(RequestError::Clients(_))
    ));
}
