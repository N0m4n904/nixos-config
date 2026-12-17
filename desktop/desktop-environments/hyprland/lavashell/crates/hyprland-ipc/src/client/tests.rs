// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use crate::WindowAddressRefusal;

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
    "class": "org.gnome.Terminal",
    "title": "noah@triceratops: ~/Documents",
    "pid": 4211
},{
    "address": "0x5d9cc9e04a80",
    "mapped": true,
    "class": "zen",
    "title": "Hyprland Wiki — Zen Browser",
    "pid": 4380
}]"#;

#[test]
fn the_window_list_keeps_address_class_and_title_of_every_window() -> Result<(), ClientTestFailure>
{
    assert_eq!(
        Client::list_from_json(TWO_WINDOWS)?,
        [
            Client {
                address: "0x5d9cc9cf1200".parse()?,
                class: "org.gnome.Terminal".to_owned(),
                title: "noah@triceratops: ~/Documents".to_owned(),
            },
            Client {
                address: "0x5d9cc9e04a80".parse()?,
                class: "zen".to_owned(),
                title: "Hyprland Wiki — Zen Browser".to_owned(),
            },
        ]
    );
    Ok(())
}

#[test]
fn an_empty_session_lists_no_window() -> Result<(), RequestError> {
    assert_eq!(Client::list_from_json("[]")?, []);
    Ok(())
}

#[test]
fn a_window_without_a_valid_address_makes_the_list_unreadable() {
    let broken = r#"[{ "address": "5d9cc9cf1200", "class": "zen", "title": "Zen" }]"#;
    assert!(matches!(
        Client::list_from_json(broken),
        Err(RequestError::Clients(_))
    ));
}
